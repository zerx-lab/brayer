// Every guide and component page as Markdown, at the page's address with .md.
import type { APIRoute, GetStaticPaths } from "astro";
import { defaultLocale, localeKeys } from "../../i18n";
import { componentPages, cssPage, guidePages } from "../../lib/markdown";

export const getStaticPaths = (async () => {
	const pages = await Promise.all(
		localeKeys.map(async locale =>
			[
				...(await guidePages(locale)),
				...componentPages(locale, "components"),
				...componentPages(locale, "base"),
				...(locale === defaultLocale ? [cssPage()] : []),
			].map(({ path, text }) => {
				const parts = [...(locale === defaultLocale ? [] : [locale]), ...path.split("/")];
				return {
					params: { page: parts.pop(), dir: parts.join("/") || undefined },
					props: { text },
				};
			}),
		),
	);
	return pages.flat();
}) satisfies GetStaticPaths;

export const GET: APIRoute = ({ props }) =>
	new Response(props.text, { headers: { "Content-Type": "text/markdown; charset=utf-8" } });
