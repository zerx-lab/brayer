#!/usr/bin/env bun
// Composes the framework revision Brayer would build on next, upstream's main
// plus the topics in fork.json, and reports it. Changes no branch, tag or pin.
// A topic whose PR was merged is left out: upstream's version of it counts.
//
// `--pinned` composes the revision in Cargo.toml again, from the same upstream
// and topic commits, less the topics turned `off` in fork.json since. That
// takes a bad topic out of a release without anything else changing.
//
// Exit status: 0 composed, 1 error, 2 conflict or something to decide
// (`decide` in the report). The report is also written to
// target/sync/report.json.

import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { $ } from "bun";
import { compose, Git, type Source, sources, stuck, type Topic, without } from "./compose";

type Config = {
	upstream: { url: string; branch: string };
	fork: { url: string; path: string };
	ignoredPaths: string[];
	topics: Topic[];
};

const ROOT = resolve(import.meta.dir, "..");
const config: Config = await Bun.file(`${ROOT}/fork.json`).json();
const git = new Git(resolve(ROOT, config.fork.path));

const UPSTREAM = "refs/brayer/upstream";
const topicRef = (branch: string) => `refs/brayer/topics/${branch}`;
const fetch = (url: string, specs: string[]) =>
	git.run(["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", url, ...specs]);

function fetchRefs() {
	fetch(config.upstream.url, [`+refs/heads/${config.upstream.branch}:${UPSTREAM}`]);
	const heads = new Set(
		git
			.out("ls-remote", "--heads", config.fork.url)
			.split("\n")
			.map(line => line.split("\t")[1]),
	);
	// A branch deleted once its PR landed keeps the ref of its last fetch.
	const present = config.topics.filter(t => heads.has(`refs/heads/${t.branch}`));
	if (present.length > 0) {
		fetch(
			config.fork.url,
			present.map(t => `+refs/heads/${t.branch}:${topicRef(t.branch)}`),
		);
	}
}

/** What Cargo.toml pins, as it was composed. */
async function pinned() {
	const manifest = await Bun.file(`${ROOT}/Cargo.toml`).text();
	const revs = new Set([...manifest.matchAll(/\brev = "([0-9a-f]{40})"/g)].map(m => m[1]));
	if (revs.size !== 1) throw new Error(`Cargo.toml pins ${revs.size} framework revisions, not one`);
	const [rev] = revs;
	fetch(config.fork.url, [`+${rev}:refs/brayer/pinned`]);
	const { upstream, topics } = sources(git, rev);
	const needs = new Map(config.topics.map(t => [t.branch, t.needs]));
	return { upstream, topics: topics.map(t => ({ ...t, needs: needs.get(t.name) })) };
}

/** Upstream's main and the topics it has not merged. */
async function latest() {
	const repo = new URL(config.upstream.url).pathname.slice(1);
	// Asked before the fetch, so what is merged is in the main fetched.
	const states = await Promise.all(
		config.topics.map(async t =>
			t.pr ? (await $`gh pr view ${t.pr} -R ${repo} --json state -q .state`.text()).trim() : "",
		),
	);
	fetchRefs();
	const topics: Source[] = [];
	config.topics.forEach((t, i) => {
		if (states[i] === "MERGED") {
			left.push({ topic: t.branch, why: `#${t.pr} was merged, remove it from fork.json` });
			return;
		}
		if (states[i] === "CLOSED" && !t.keep && !t.off) {
			decide.push(`${t.branch}: #${t.pr} was closed unmerged, say why Brayer has it in keep, or turn it off`);
		}
		topics.push({ name: t.branch, commit: git.out("rev-parse", topicRef(t.branch)), needs: t.needs });
	});
	return { upstream: git.out("rev-parse", UPSTREAM), topics };
}

const flags = process.argv.slice(2);
if (flags.some(flag => flag !== "--pinned")) throw new Error("usage: bun run sync [--pinned]");
for (const t of config.topics) {
	const unknown = t.needs?.find(name => !config.topics.some(other => other.branch === name));
	if (unknown) throw new Error(`${t.branch} needs ${unknown}, which is not in fork.json`);
}

const left: { topic: string; why: string }[] = [];
const decide: string[] = [];
const { upstream, topics } = await (flags.length > 0 ? pinned() : latest());
const off = new Map(config.topics.flatMap(t => (t.off ? [[t.branch, t.off] as const] : [])));
const used = without(topics, off.keys());
for (const { name } of topics) {
	if (!used.some(t => t.name === name)) left.push({ topic: name, why: off.get(name) ?? "needs a topic that is off" });
}
const next = compose(git, upstream, used, config.ignoredPaths);
if (next.ok) decide.push(...stuck(git, upstream, used, config.ignoredPaths));
const report = `${JSON.stringify({ upstream, ...next, left, decide }, null, "\t")}\n`;
mkdirSync(`${ROOT}/target/sync`, { recursive: true });
await Bun.write(`${ROOT}/target/sync/report.json`, report);
console.log(report);
process.exit(next.ok && decide.length === 0 ? 0 : 2);
