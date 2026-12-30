// Composes `next` = upstream + every topic branch as merge commits, in the
// object database alone: no worktree, index or branch of the fork is touched.
// The same inputs give the same commit id.

export type Topic = { branch: string; pr?: number; keep?: string };
export type Merged = { topic: string; state: "merged" | "landed" | "empty"; ignored: string[] };
export type Composed =
	| { ok: true; commit: string; topics: Merged[] }
	| { ok: false; topic: string; conflicts: string[]; topics: Merged[] };

export class Git {
	constructor(readonly dir: string) {}

	run(args: string[], opts: { env?: Record<string, string>; stdin?: string; codes?: number[] } = {}) {
		const p = Bun.spawnSync(["git", "-C", this.dir, ...args], {
			env: { ...process.env, ...opts.env },
			stdin: opts.stdin === undefined ? "ignore" : Buffer.from(opts.stdin),
		});
		if (p.exitCode === null || !(opts.codes ?? [0]).includes(p.exitCode)) {
			throw new Error(`git ${args.join(" ")} (${p.exitCode}): ${p.stderr.toString().trim()}`);
		}
		return { code: p.exitCode, out: p.stdout.toString() };
	}

	out(...args: string[]) {
		return this.run(args).out.trim();
	}

	isAncestor(a: string, b: string) {
		return this.run(["merge-base", "--is-ancestor", a, b], { codes: [0, 1] }).code === 0;
	}
}

/** `tree` with `paths` as they are in `from` (absent there: removed). */
function takePaths(git: Git, tree: string, from: string, paths: string[]): string {
	const index = `${git.out("rev-parse", "--absolute-git-dir")}/brayer-index-${process.pid}`;
	const env = { GIT_INDEX_FILE: index };
	try {
		git.run(["read-tree", tree], { env });
		for (const path of paths) {
			const entry = git.out("ls-tree", from, "--", path);
			if (entry) {
				const [mode, , id] = entry.split(/\s+/);
				git.run(["update-index", "--add", "--cacheinfo", `${mode},${id},${path}`], { env });
			} else {
				git.run(["update-index", "--force-remove", "--", path], { env });
			}
		}
		return git.run(["write-tree"], { env }).out.trim();
	} finally {
		Bun.spawnSync(["rm", "-f", index]);
	}
}

/** Merges `topics` (name and commit) onto `upstream` in order. A conflict only
 * in `ignoredPaths` keeps the side already composed. */
export function compose(
	git: Git,
	upstream: string,
	topics: { name: string; commit: string }[],
	ignoredPaths: string[],
): Composed {
	let head = git.out("rev-parse", `${upstream}^{commit}`);
	const base = head;
	const done: Merged[] = [];
	for (const { name, commit } of topics) {
		if (git.isAncestor(commit, base)) {
			done.push({ topic: name, state: "landed", ignored: [] });
			continue;
		}
		const merge = git.run(["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", head, commit], {
			codes: [0, 1],
		});
		let [tree, ...conflicts] = merge.out.split("\0").filter(Boolean);
		const real = conflicts.filter(path => !ignoredPaths.includes(path));
		if (real.length > 0) return { ok: false, topic: name, conflicts: real, topics: done };
		if (conflicts.length > 0) tree = takePaths(git, tree, head, conflicts);
		if (tree === git.out("rev-parse", `${head}^{tree}`)) {
			done.push({ topic: name, state: "empty", ignored: conflicts });
			continue;
		}
		const time = Math.max(...[head, commit].map(c => Number(git.out("show", "-s", "--format=%ct", c))));
		const who = { NAME: "Brayer sync", EMAIL: "sync@brayer.invalid", DATE: `${time} +0000` };
		const env = Object.fromEntries(
			["AUTHOR", "COMMITTER"].flatMap(role => Object.entries(who).map(([k, v]) => [`GIT_${role}_${k}`, v])),
		);
		head = git
			.run(["commit-tree", "--no-gpg-sign", tree, "-p", head, "-p", commit], { env, stdin: `merge: ${name}\n` })
			.out.trim();
		done.push({ topic: name, state: "merged", ignored: conflicts });
	}
	return { ok: true, commit: head, topics: done };
}
