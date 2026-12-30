// The framework's source at the revision Cargo.toml pins, as Cargo downloaded
// it: what the site says about the framework moves with the pin.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { framework } from "./links";

interface Metadata {
	packages: { name: string; source: string | null; manifest_path: string }[];
}

let found: { root: string; revision: string } | undefined;

function checkout() {
	if (found) return found;
	// The web is what the site's gallery is built for, so all of it is there.
	const metadata = execFileSync(
		"cargo",
		["metadata", "--format-version", "1", "--locked", "--filter-platform", "wasm32-unknown-unknown"],
		{ cwd: "..", encoding: "utf8", maxBuffer: 1 << 28 },
	);
	const ui = (JSON.parse(metadata) as Metadata).packages.find(({ name }) => name === "stencil-ui");
	const revision = ui?.source?.split("#")[1];
	if (!ui || !revision) throw new Error("Cargo.toml no longer takes stencil-ui from Git");
	// lib/ui/Cargo.toml
	found = { root: resolve(ui.manifest_path, "../../.."), revision };
	return found;
}

/** The framework's own list of the CSS it supports, without its title. */
export function cssReference(): string {
	const { root, revision } = checkout();
	const text = readFileSync(join(root, "docs/src/styles/css-summary.md"), "utf8");
	return text
		.replace(/^# .*\n+/, "")
		.replaceAll(/\]\((\w[\w-]*\.md)/g, `](${framework}/blob/${revision}/docs/src/styles/$1`)
		.trimEnd();
}

/** What the AI guide is based on: the framework's rules for its own agents. */
const ruleSources = [
	"AGENTS.md",
	".omp/rules",
	".omp/skills/design-rulebook/SKILL.md",
	".omp/skills/design-rulebook/references/native-and-mobile.md",
	".omp/skills/native-app-design/SKILL.md",
];

/** The Git blob of each rule file, as the guide's author last read them. */
export const reviewedFile = "src/lib/framework-rules.json";
export type Blobs = Record<string, string>;

export function pinnedRules(): Blobs {
	const { root } = checkout();
	const files = ruleSources.flatMap(source => {
		if (!existsSync(join(root, source))) return [];
		if (source.endsWith(".md")) return [source];
		return readdirSync(join(root, source))
			.sort()
			.map(name => `${source}/${name}`);
	});
	return Object.fromEntries(
		files.map(file => {
			const content = readFileSync(join(root, file));
			return [file, createHash("sha1").update(`blob ${content.length}\0`).update(content).digest("hex")];
		}),
	);
}

export function reviewedRules(): Blobs {
	return JSON.parse(readFileSync(reviewedFile, "utf8")) as Blobs;
}

/** The rule files that differ from the reviewed ones, or came or went. */
export function changedRules(): string[] {
	const [reviewed, pinned] = [reviewedRules(), pinnedRules()];
	return [...new Set([...Object.keys(reviewed), ...Object.keys(pinned)])].filter(
		file => reviewed[file] !== pinned[file],
	);
}
