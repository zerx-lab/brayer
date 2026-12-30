// The gallery's pages, read from its Rust source: the site keeps no second list
// of components and shows the code that really runs.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

/** Astro and the scripts both run in website/. */
const pagesDir = resolve("../examples/gallery/src/pages");

export interface GalleryPage {
	id: string;
	title: string;
	group: string;
	about: string;
	/** The stocks app spans several files and has none. */
	source?: PageSource;
}

export interface PageSource {
	/** Path in the repository. */
	file: string;
	/** Line of the page's function, counted from 1. */
	line: number;
	/** The page's function after the file's private items it uses. */
	code: string;
	/** Titles of the page's demos. */
	demos: string[];
	/** The `brayer` module its components come from. */
	library: "base" | "kit";
	/** The types of `library` it mounts or names. */
	types: string[];
}

interface Item {
	name: string;
	line: number;
	text: string;
}

const files = new Map<string, { text: string; items: Item[] }>();

function rustFile(module: string) {
	let file = files.get(module);
	if (!file) {
		const text = readFileSync(resolve(pagesDir, `${module}.rs`), "utf8");
		file = { text, items: topLevelItems(text) };
		files.set(module, file);
	}
	return file;
}

/** Splits rustfmt's output at items that start in the first column. */
function topLevelItems(text: string): Item[] {
	const lines = text.split("\n");
	const items: Item[] = [];
	let start = -1;
	for (let i = 0; i < lines.length; i++) {
		const line = lines[i] ?? "";
		if (line === "") {
			start = -1;
			continue;
		}
		if (start < 0 && /^(\/\/\/|#\[)/.test(line)) start = i;
		const head = /^(?:pub )?(?:const |static |struct |enum |type |fn |impl(?:<[^>]*>)? (?:.* for )?)(\w+)/.exec(line);
		if (!head?.[1]) continue;
		const first = start < 0 ? i : start;
		let end = i;
		while (end < lines.length && !/^(?:\S.*[;}]|[;}\])]+;?)$/.test(lines[end] ?? "")) end++;
		items.push({ name: head[1], line: i + 1, text: lines.slice(first, end + 1).join("\n") });
		i = end;
		start = -1;
	}
	return items;
}

function pageSource(module: string, name: string): PageSource {
	const { text, items } = rustFile(module);
	const page = items.find(item => item.name === name);
	if (!page) throw new Error(`${module}.rs has no function ${name}`);

	// Public functions are pages, which share names with other pages' variables.
	const helpers = items.filter(item => !/^pub fn /m.test(item.text));
	const used = new Set<Item>([page]);
	for (const item of used) {
		const names = item.text.replace(/\/\/.*|"(?:\\.|[^"\\])*"/g, "");
		for (const other of helpers) {
			if (new RegExp(`\\b${other.name}\\b`).test(names)) used.add(other);
		}
	}
	const code = items
		.filter(item => used.has(item) && item !== page)
		.concat(page)
		.map(item => item.text)
		.join("\n\n");

	const library = module === "base" ? "base" : "kit";
	const imported = new RegExp(`\\b${library}::\\{([^}]*)\\}`).exec(text)?.[1]?.match(/\b[A-Z]\w+/g) ?? [];
	return {
		file: `examples/gallery/src/pages/${module}.rs`,
		line: page.line,
		code,
		demos: [...page.text.matchAll(/\bdemo\(\s*doc,\s*page,\s*"([^"]+)"/g)].map(match => match[1] as string),
		library,
		// Not another type's variant, such as `Tag::Input`.
		types: imported.filter(type => new RegExp(`(?<!::)\\b${type}\\b`).test(code)),
	};
}

function readPages(): GalleryPage[] {
	const { text } = rustFile("mod");
	const list = text.slice(text.indexOf("pub static PAGES"));
	const groups = new Map([...text.matchAll(/^const (\w+): &str = "([^"]+)";/gm)].map(match => [match[1], match[2]]));
	const group = (name = "") => {
		const title = groups.get(name);
		if (!title) throw new Error(`unknown gallery group ${name}`);
		return title;
	};

	const pages: (GalleryPage & { at: number })[] = [];
	for (const match of list.matchAll(
		/Page \{\s*id:\s*"([^"]+)",\s*title:\s*"([^"]+)",\s*group:\s*(\w+),\s*icon:[^,]+,\s*about:\s*"([^"]+)"/g,
	)) {
		const [, id = "", title = "", name, about = ""] = match;
		pages.push({ at: match.index, id, title, group: group(name), about });
	}
	for (const match of list.matchAll(
		/demos!\(\s*"([^"]+)",\s*"([^"]+)",\s*(\w+),\s*\w+,\s*"([^"]+)",\s*(\w+)::(\w+),?\s*\)/g,
	)) {
		const [, id = "", title = "", name, about = "", module = "", fn = ""] = match;
		pages.push({ at: match.index, id, title, group: group(name), about, source: pageSource(module, fn) });
	}

	const expected = list.match(/demos!\(|\bPage \{/g)?.length ?? 0;
	if (pages.length === 0 || pages.length !== expected) {
		throw new Error(`read ${pages.length} of ${expected} gallery pages from mod.rs`);
	}
	return pages.sort((a, b) => a.at - b.at).map(({ at: _, ...page }) => page);
}

export const galleryPages = readPages();

/** The pages that show a component. */
export const components = galleryPages.filter(
	(page): page is GalleryPage & { source: PageSource } => page.source !== undefined,
);

export type Component = (typeof components)[number];

/** Each a menu of the site, a path and a section of the dictionaries. */
export type Catalog = "components" | "base";

export function catalogOf(component: Component): Catalog {
	return component.source.library === "base" ? "base" : "components";
}

export const catalogs: Record<Catalog, Component[]> = {
	components: components.filter(component => catalogOf(component) === "components"),
	base: components.filter(component => catalogOf(component) === "base"),
};

/** Its name in the address: the gallery tells the unstyled ones apart by a prefix. */
export function componentSlug(component: Component): string {
	return catalogOf(component) === "base" ? component.id.replace(/^base-/, "") : component.id;
}

export function componentPath(component: Component): string {
	return `${catalogOf(component)}/${componentSlug(component)}`;
}

/** The line that brings its types into scope, if it has any. */
export function importOf({ source: { library, types } }: Component): string | undefined {
	if (types.length === 0) return undefined;
	return `use brayer::${library}::${types.length > 1 ? `{${types.join(", ")}}` : types[0]};`;
}
