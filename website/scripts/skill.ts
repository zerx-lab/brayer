// Writes skills/brayer, the skill `npx skills add zerx-lab/brayer` installs,
// from the built site: the rules of the AI guide, with the guides, components
// and CSS reference beside them, so that an agent needs no website.
//
// Only tools/release.ts runs it, so the skill always describes the last
// release, on main too. Edit the guides, never the skill.
//
//   bun run build && bun run skill
import { mkdirSync, rmSync } from "node:fs";
import { dirname, relative } from "node:path";
import { tag } from "../src/lib/setup";

const site = new URL(process.env.SITE_URL ?? "https://brayer.pages.dev/").href;
const out = "../skills/brayer";

const built = (path: string) => Bun.file(`dist/${path}`).text();

const index = await built("llms.txt");
const entries = [...index.matchAll(/^- \[(.+?)\]\((\S+)\.md\): (.*)$/gm)].map(([, title = "", url = "", about = ""]) => {
	if (!url.startsWith(site)) throw new Error(`${url} is not under ${site}: build with the same SITE_URL`);
	return { title, about, path: url.slice(site.length) };
});
const references = entries.filter(({ path }) => path !== "docs/ai");
const inSection = (section: string) => references.filter(({ path }) => path.startsWith(`${section}/`));
if (!inSection("docs").length || !inSection("components").length || !inSection("base").length) {
	throw new Error("dist/llms.txt no longer lists the guides and components");
}

/** Where the skill has what the site serves at a link. */
const files = new Map([
	...references.map(({ path }) => [`${site}${path}.md`, `references/${path}.md`] as const),
	[`${site}docs/ai.md`, "SKILL.md"],
	[`${site}components/`, "references/index.md"],
	[`${site}base/`, "references/index.md"],
]);

/** `text` as the skill's `file`, its links to the site turned into links between files. */
function localize(file: string, text: string): string {
	return text.replace(/\]\(([^)#\s]+)(#[^)]*)?\)/g, (link, url: string, anchor = "") => {
		const target = files.get(url);
		return target ? `](${relative(dirname(file), target)}${anchor})` : link;
	});
}

async function write(file: string, text: string) {
	const local = localize(file, text);
	const left = local.match(new RegExp(`\\]\\(${RegExp.escape(site)}(?!llms)[^)]*`));
	if (left) throw new Error(`${file} still needs the website: ${left[0]}`);
	mkdirSync(dirname(`${out}/${file}`), { recursive: true });
	await Bun.write(`${out}/${file}`, local);
}

const list = (pages: typeof entries) =>
	pages.map(({ title, about, path }) => `- [${title}](${site}${path}.md): ${about}`).join("\n");

const guide = await built("docs/ai.md");
const rules = guide.slice(guide.indexOf("\n## General rules\n")).trim();
if (!rules.startsWith("## General rules")) throw new Error("the AI guide has no section General rules");

rmSync(out, { recursive: true, force: true });
await write(
	"SKILL.md",
	`---
name: brayer
description: Build native Rust apps with Brayer, the UI framework with a DOM, CSS and a GPU renderer. Covers the ui! macro, components, the supported CSS, themes, headless screenshots and tests, and builds for desktop, web and mobile. Use when writing, reviewing, styling, testing or debugging code in a project whose Cargo.toml depends on brayer, or when starting one.
license: MIT
metadata:
  version: "${tag.slice(1)}"
---

# Brayer

This skill describes Brayer ${tag}. Compare that with the \`tag\` in the project's \`Cargo.toml\` before you rely on it.

Everything you need is in \`references/\`. Read what the task calls for:

${list(references.filter(({ path }) => !path.startsWith("components/") && !path.startsWith("base/")))}
- [Component index](${site}components/): every component of \`brayer::kit\` and \`brayer::base\`, each with code that compiles

${rules}
`,
);
await write(
	"references/index.md",
	`# Components

## Finished components (\`brayer::kit\`)

${list(inSection("components"))}

## Unstyled components (\`brayer::base\`)

${list(inSection("base"))}
`,
);
for (const { path } of references) {
	const text = await built(`${path}.md`);
	// SKILL.md says which version all of it is about.
	const body = text.replace(/^This describes Brayer .*\n\n/m, "");
	if (body === text) throw new Error(`${path}.md does not name its version`);
	await write(`references/${path}.md`, body);
}
console.log(`skills/brayer describes ${tag}: ${references.length + 2} files`);
