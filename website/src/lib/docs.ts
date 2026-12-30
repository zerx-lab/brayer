import { getCollection } from "astro:content";
import { defaultLocale, type Locale, localeKeys } from "../i18n";

const entries = await getCollection("docs");

/** The slugs `locale` has a guide for. */
const slugs = (locale: Locale) =>
	entries
		.filter(entry => entry.id.startsWith(`${locale}/`))
		.map(entry => entry.id.slice(locale.length + 1))
		.sort();

// Every page links to itself in the other languages, so each guide needs all.
for (const locale of localeKeys) {
	if (slugs(locale).join() !== slugs(defaultLocale).join()) {
		throw new Error(`src/content/docs: ${locale} has [${slugs(locale)}], ${defaultLocale} has [${slugs(defaultLocale)}]`);
	}
}

/** The guides of a language, in reading order. */
export async function docs(locale: Locale) {
	return entries
		.filter(entry => entry.id.startsWith(`${locale}/`))
		.sort((a, b) => a.data.order - b.data.order)
		.map(entry => ({ ...entry, path: `docs/${entry.id.slice(locale.length + 1)}` }));
}
