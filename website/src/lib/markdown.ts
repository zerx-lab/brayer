// The site as Markdown, which coding agents read better than pages. It has the
// same sources as the pages.
import { defaultLocale, dictionaries, fileHref, href, type Locale } from "../i18n";
import { componentText } from "../i18n/components";
import { docs } from "./docs";
import { cssReference } from "./framework";
import { type Catalog, type Component, catalogs, componentPath, importOf } from "./gallery";
import { repository, source } from "./links";
import * as setup from "./setup";

export interface MarkdownPage {
	/** Its address in every language, without the ending. */
	path: string;
	title: string;
	about: string;
	text: string;
}

const absolute = (address: string) => new URL(address, import.meta.env.SITE).href;
const fence = (lang: string, code: string) => `\`\`\`${lang}\n${code.trimEnd()}\n\`\`\``;

function page(locale: Locale, path: string, title: string, about: string, body: string): MarkdownPage {
	const guides = `${repository}/tree/${setup.tag}/website/src/content/docs/${locale}`;
	const text = `# ${title}\n\n> ${about}\n\n${dictionaries[locale].markdown.version(setup.tag, guides)}\n\n${body}\n`;
	return { path, title, about, text };
}

/** A guide's body with the code its components show, and links that work anywhere. */
function guideBody(locale: Locale, path: string, body: string): string {
	const code: Record<string, string> = setup;
	const text = body.replace(/^(import .*\n)+/m, "").replace(
		/^<GuideCode code=\{(\w+)\} lang="(\w+)" \/>$/gm,
		(_, name: string, lang: string) => {
			if (!code[name]) throw new Error(`${path}: lib/setup.ts has no ${name}`);
			return fence(lang, code[name]);
		},
	);
	const component = text.replace(/^```[\s\S]*?^```$/gm, "").match(/^<[A-Z].*/m);
	if (component) throw new Error(`${path}: no Markdown for ${component[0]}`);

	const address = absolute(href(locale, path));
	return text
		.replace(/\]\((\.\.?\/[^)]+)\)/g, (_, link: string) => {
			const url = new URL(link, address);
			url.pathname = url.pathname.replace(/(\/(?:docs|components|base)\/[^/]+)\/$/, "$1.md");
			return `](${decodeURI(url.href)})`;
		})
		.trim();
}

function componentPage(locale: Locale, component: Component): MarkdownPage {
	const { title, about } = componentText(locale, component);
	const { file, line, code } = component.source;
	const use = importOf(component);
	const body = [
		...(use ? [fence("rust", use)] : []),
		dictionaries[locale].markdown.source(`${source}/${file}#L${line}`),
		fence("rust", code),
	].join("\n\n");
	return page(locale, componentPath(component), title, about, body);
}

export async function guidePages(locale: Locale): Promise<MarkdownPage[]> {
	return (await docs(locale)).map(({ path, data, body = "" }) =>
		page(locale, path, data.title, data.description, guideBody(locale, path, body)),
	);
}

export function componentPages(locale: Locale, catalog: Catalog): MarkdownPage[] {
	return catalogs[catalog].map(component => componentPage(locale, component));
}

/** The framework's own reference, which is in English only. */
export function cssPage(): MarkdownPage {
	const { cssTitle, cssAbout } = dictionaries[defaultLocale].markdown;
	return page(defaultLocale, "css", cssTitle, cssAbout, cssReference());
}

/** llms.txt: what there is to read, see https://llmstxt.org. */
export async function index(locale: Locale): Promise<string> {
	const t = dictionaries[locale];
	const list = (pages: MarkdownPage[]) =>
		pages.map(({ path, title, about }) => `- [${title}](${absolute(fileHref(locale, `${path}.md`))}): ${about}`);
	const css = absolute(fileHref(defaultLocale, "css.md"));
	const rules = absolute(fileHref(locale, "docs/ai.md"));
	return `${[
		"# Brayer",
		`> ${t.home.description}`,
		t.markdown.version(setup.tag, `${repository}/tree/${setup.tag}/website/src/content/docs/${locale}`),
		t.markdown.rules(rules),
		`## ${t.docs.heading}`,
		[...list(await guidePages(locale)), `- [${t.markdown.cssTitle}](${css}): ${t.markdown.cssAbout}`].join("\n"),
		`## ${t.components.heading} (\`brayer::kit\`)`,
		list(componentPages(locale, "components")).join("\n"),
		`## ${t.base.heading} (\`brayer::base\`)`,
		list(componentPages(locale, "base")).join("\n"),
		"## Optional",
		`- [llms-full.txt](${absolute(fileHref(locale, "llms-full.txt"))}): ${t.markdown.full}`,
	].join("\n\n")}\n`;
}

/** llms-full.txt: all of it. */
export async function full(locale: Locale): Promise<string> {
	return [
		...(await guidePages(locale)),
		cssPage(),
		...componentPages(locale, "components"),
		...componentPages(locale, "base"),
	]
		.map(({ text }) => text)
		.join("\n---\n\n");
}
