import { en } from "./en";
import { defaultLocale, type Locale, localeKeys } from "./locales";
import { zh } from "./zh";

export * from "./locales";

type Widen<T> = T extends string
	? string
	: T extends (...args: infer A) => string
		? (...args: A) => string
		: { [K in keyof T]: Widen<T[K]> };

/** Every text of the site's own pages; `en` sets the shape. */
export type Dictionary = Widen<typeof en>;

export const dictionaries: Record<Locale, Dictionary> = { en, zh };

const base = import.meta.env.BASE_URL.replace(/\/$/, "");

/** The address of a file under public/ or of an endpoint. */
export const asset = (path: string) => `${base}/${path}`;

/** The address of a page, whose `path` is the same in every language ("docs/testing"). */
export function href(locale: Locale, path = ""): string {
	const parts = [base, locale === defaultLocale ? "" : locale, path].filter(Boolean);
	return `${parts.join("/")}/`.replace(/^(?!\/)/, "/");
}

/** The address of a file that every language has its own of ("docs/testing.md"). */
export const fileHref = (locale: Locale, path: string) => href(locale, path).slice(0, -1);

/** One route per language for `[...lang]` pages. */
export function localeRoutes() {
	return localeKeys.map(locale => ({
		params: { lang: locale === defaultLocale ? undefined : locale },
		props: { locale },
	}));
}
