// Shows how the framework's rules for its own agents changed since the AI guide
// was last brought in line with them. The site does not build until they are
// read:
//
//   bun run rules             the changes
//   bun run rules --reviewed  the guide covers them, record it
import { resolve } from "node:path";
import { $ } from "bun";
import fork from "../../fork.json";
import { changedRules, pinnedRules, reviewedFile, reviewedRules } from "../src/lib/framework";

if (process.argv.includes("--reviewed")) {
	await Bun.write(reviewedFile, `${JSON.stringify(pinnedRules(), null, "\t")}\n`);
	console.log(`Recorded in website/${reviewedFile}`);
	process.exit();
}

const git = $.cwd(resolve("..", fork.fork.path));
const [reviewed, pinned] = [reviewedRules(), pinnedRules()];
const changed = changedRules();
for (const file of changed) {
	const [before, after] = [reviewed[file], pinned[file]];
	console.log(`\n=== ${file}${before ? "" : " (new)"}${after ? "" : " (removed)"}`);
	if (before && after) await git`git --no-pager diff ${before} ${after}`;
	else await git`git --no-pager show ${before ?? after}`;
}
console.log(
	changed.length > 0
		? "\nUpdate website/src/content/docs/*/ai.md where a change concerns apps, then run `bun run rules --reviewed`."
		: "The AI guide covers the framework's current rules.",
);
