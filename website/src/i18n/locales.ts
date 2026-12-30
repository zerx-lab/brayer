/**
 * The site's languages. The default one lives at the root, the others under
 * their key. A new language needs a line here, a dictionary and its docs; the
 * type checker and the build name what is missing.
 */
export const locales = {
	en: { lang: "en", og: "en_US", label: "English" },
	zh: { lang: "zh-Hans", og: "zh_CN", label: "简体中文" },
} as const;

export type Locale = keyof typeof locales;

export const defaultLocale = "en" satisfies Locale;
export const localeKeys = Object.keys(locales) as Locale[];
