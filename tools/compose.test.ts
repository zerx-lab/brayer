import { afterAll, beforeAll, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { compose, Git, sources, stuck, without } from "./compose";

let dir: string;
let git: Git;

function commit(from: string, branch: string, files: Record<string, string>) {
	git.run(["checkout", "-q", "-B", branch, from]);
	for (const [name, text] of Object.entries(files)) writeFileSync(join(dir, name), text);
	git.run(["add", "-A"]);
	git.run(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", "commit", "-qm", branch]);
	return { name: branch, commit: git.out("rev-parse", "HEAD") };
}

beforeAll(() => {
	dir = mkdtempSync(join(tmpdir(), "brayer-compose-"));
	git = new Git(dir);
	git.run(["init", "-q", "-b", "root"]);
	const empty = git.run(["mktree"], { stdin: "" }).out.trim();
	const who = { GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@t", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@t" };
	const first = git.run(["commit-tree", "--no-gpg-sign", empty], { env: who, stdin: "first\n" }).out.trim();
	commit(first, "root", { "a.rs": "a\n", "b.rs": "b\n", LOG: "log\n" });
});
afterAll(() => rmSync(dir, { recursive: true, force: true }));

test("topics merge, and the same inputs give the same commit", () => {
	const topics = [commit("root", "one", { "a.rs": "a1\n" }), commit("root", "two", { "b.rs": "b2\n" })];
	const next = compose(git, "root", topics, []);
	if (!next.ok) throw new Error("conflict");
	expect(git.out("show", `${next.commit}:a.rs`)).toBe("a1");
	expect(git.out("show", `${next.commit}:b.rs`)).toBe("b2");
	expect(compose(git, "root", topics, [])).toEqual(next);
});

test("a conflict names the topic and its files", () => {
	const topics = [commit("root", "left", { "a.rs": "left\n" }), commit("root", "right", { "a.rs": "right\n" })];
	expect(compose(git, "root", topics, [])).toMatchObject({ ok: false, topic: "right", conflicts: ["a.rs"] });
});

test("a conflict in an ignored path keeps the composed side and the topic's other changes", () => {
	const topics = [
		commit("root", "log1", { LOG: "one\n" }),
		commit("root", "log2", { LOG: "two\n", "b.rs": "b3\n" }),
	];
	const next = compose(git, "root", topics, ["LOG"]);
	if (!next.ok) throw new Error("conflict");
	expect(git.out("show", `${next.commit}:LOG`)).toBe("one");
	expect(git.out("show", `${next.commit}:b.rs`)).toBe("b3");
});

test("a composed commit gives back its sources, and composes the same without one of them", () => {
	const topics = [commit("root", "one", { "a.rs": "a1\n" }), commit("root", "two", { "b.rs": "b2\n" })];
	const next = compose(git, "root", topics, []);
	if (!next.ok) throw new Error("conflict");
	const from = sources(git, next.commit);
	expect(from).toEqual({ upstream: git.out("rev-parse", "root"), topics });
	expect(compose(git, from.upstream, from.topics, [])).toMatchObject({ commit: next.commit });
	const less = compose(git, from.upstream, without(from.topics, ["one"]), []);
	if (!less.ok) throw new Error("conflict");
	expect(git.out("show", `${less.commit}:a.rs`)).toBe("a");
	expect(git.out("show", `${less.commit}:b.rs`)).toBe("b2");
});

test("leaving a topic out takes along what needs it, whatever the order", () => {
	const topics = [
		{ name: "third", commit: "", needs: ["second"] },
		{ name: "second", commit: "", needs: ["first"] },
		{ name: "first", commit: "" },
		{ name: "other", commit: "" },
	];
	expect(without(topics, ["first"]).map(t => t.name)).toEqual(["other"]);
	expect(without(topics, ["third"]).map(t => t.name)).toEqual(["second", "first", "other"]);
});

test("a topic built on another must say so", () => {
	commit("root", "lower", { "a.rs": "low\n" });
	const upper = commit("lower", "upper", { "b.rs": "up\n" });
	// `lower` moved on since `upper` was cut from it.
	const lower = commit("lower", "lower", { LOG: "more\n" });
	expect(stuck(git, "root", [lower, upper], [])).toEqual([expect.stringContaining("lower and upper share commits")]);
	expect(stuck(git, "root", [lower, { ...upper, needs: ["lower"] }], [])).toEqual([]);
});

test("topics that conflict once another is gone are reported", () => {
	// `both` has the edits of `x` and `y`, which conflict by themselves.
	const x = commit("root", "x", { "a.rs": "x\n" });
	const both = commit("x", "both", { "a.rs": "y\n" });
	const y = commit("root", "y", { "a.rs": "y\n" });
	const found = stuck(git, "root", [x, { ...both, needs: [] }, y], []);
	expect(found).toContainEqual("without both, y conflicts in a.rs");
});

test("topics upstream already has are dropped", () => {
	const landed = commit("root", "landed", { "a.rs": "new\n" });
	const upstream = commit("landed", "upstream", { "b.rs": "up\n" });
	const picked = commit("root", "picked", { "a.rs": "new\n" });
	const next = compose(git, upstream.commit, [landed, picked], []);
	expect(next).toMatchObject({ ok: true, commit: upstream.commit });
	expect(next.topics.map(t => t.state)).toEqual(["landed", "empty"]);
});
