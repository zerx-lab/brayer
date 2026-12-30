#!/usr/bin/env bun
// Composes the framework revision Brayer would build on next, upstream's main
// plus the topics in fork.json, and reports it. Changes no branch, tag or pin.
//
// Exit status: 0 composed, 1 error, 2 conflict. The report is also written to
// target/sync/report.json.

import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { compose, Git, type Topic } from "./compose";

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

function fetchRefs() {
	const fetch = (url: string, specs: string[]) =>
		git.run(["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", url, ...specs]);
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

fetchRefs();
const topics = config.topics.map(t => ({ name: t.branch, commit: git.out("rev-parse", topicRef(t.branch)) }));
const next = compose(git, UPSTREAM, topics, config.ignoredPaths);
const report = `${JSON.stringify({ upstream: git.out("rev-parse", UPSTREAM), ...next }, null, "\t")}\n`;
mkdirSync(`${ROOT}/target/sync`, { recursive: true });
await Bun.write(`${ROOT}/target/sync/report.json`, report);
console.log(report);
process.exit(next.ok ? 0 : 2);
