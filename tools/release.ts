#!/usr/bin/env bun
// Publishes a release: `bun run release 0.2.0` sets the version, checks the
// crates and the website, writes the skill for coding agents, commits, tags
// `v0.2.0` and moves the `release` branch to it. The website is built from that
// branch, so its guides always describe the version they tell readers to
// install. `npx skills` reads skills/brayer from main or from a tag.

import { resolve } from "node:path";
import { $ } from "bun";

const ROOT = resolve(import.meta.dir, "..");
$.cwd(ROOT);

function fail(message: string): never {
	console.error(message);
	process.exit(1);
}

const version = process.argv[2] ?? "";
if (!/^\d+\.\d+\.\d+$/.test(version)) fail("usage: bun run release <major.minor.patch>");
const tag = `v${version}`;

if ((await $`git branch --show-current`.text()).trim() !== "main") fail("Releases are made on main.");
if (await $`git status --porcelain`.text()) fail("Commit or stash your changes first.");
await $`git fetch --quiet --tags origin`;
if (await $`git tag --list ${tag}`.text()) fail(`${tag} exists already. Published versions never change.`);
if ((await $`git merge-base --is-ancestor origin/main HEAD`.nothrow()).exitCode !== 0) fail("Pull origin/main first.");

async function replace(path: string, pattern: RegExp, text: string) {
	const file = Bun.file(`${ROOT}/${path}`);
	const before = await file.text();
	if (!pattern.test(before)) throw new Error(`${path} no longer has ${pattern}`);
	await Bun.write(file, before.replace(pattern, text));
}

try {
	await replace("Cargo.toml", /^version = ".*"$/m, `version = "${version}"`);
	for (const readme of ["README.md", "README.zh-CN.md"]) await replace(readme, /tag = "v[^"]*"/, `tag = "${tag}"`);
	await $`cargo update --workspace --offline`.quiet();
	await $`cargo test --locked -p hello -p brayer-base -p brayer`;
	await $`bun run build`.cwd(`${ROOT}/website`).quiet();
	await $`bun run skill`.cwd(`${ROOT}/website`);
	await $`git add --all skills`;
} catch (error) {
	await $`git restore --staged --worktree .`;
	await $`git clean -fdq skills`;
	fail(`Nothing was released: ${error}`);
}

/** What the release changes for apps, from the commits since the last one. */
async function notes(): Promise<string> {
	const last = await $`git describe --tags --abbrev=0`.nothrow().quiet();
	if (last.exitCode !== 0) return "第一个版本。用法见[文档](https://brayer.pages.dev/zh/docs/)。";
	const previous = last.stdout.toString().trim();
	const subjects = (await $`git log --reverse --format=%s ${previous}..HEAD`.text()).split("\n");
	const changes = subjects.filter(s => /^(feat|fix|perf|refactor|build)\b/.test(s) && !/^\w+\((website|gallery|tools)\)/.test(s));
	const setup = (await $`git diff --name-only ${previous} -- rust-toolchain.toml .cargo/config.toml`.text()).trim();
	return [
		...(setup ? [`**更新时还要同步这些文件**:${setup.split("\n").map(f => `\`${f}\``).join("、")}\n`] : []),
		...changes.map(s => `- ${s}`),
		`\n[全部改动](https://github.com/zerx-lab/brayer/compare/${previous}...${tag})`,
	].join("\n");
}
const text = await notes();

// The first release has the version the repository started with.
if (await $`git status --porcelain`.text()) await $`git commit -qam ${`chore(release): ${tag}`}`;
await $`git tag -a ${tag} -m ${tag}`;
await $`git push --atomic origin main ${tag} HEAD:refs/heads/release`;
await $`gh release create ${tag} --verify-tag --title ${tag} --notes ${text}`;
