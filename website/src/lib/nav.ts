import { dictionaries, href, type Locale } from "../i18n";
import { componentText } from "../i18n/components";
import { docs } from "./docs";
import { type Catalog, catalogs, componentPath } from "./gallery";

export interface NavGroup {
	title: string;
	items: { label: string; href: string; current: boolean }[];
}

/** The guides, with the one at `path` marked. */
export async function docsNav(locale: Locale, path: string): Promise<NavGroup[]> {
	const items = (await docs(locale)).map(doc => ({
		label: doc.data.title,
		href: href(locale, doc.path),
		current: doc.path === path,
	}));
	return [{ title: dictionaries[locale].docs.heading, items }];
}

/** The pages of `catalog` by group, with the one at `path` marked. */
export function catalogNav(locale: Locale, catalog: Catalog, path: string): NavGroup[] {
	const names: Record<string, string> = dictionaries[locale][catalog].groups;
	return Object.entries(Object.groupBy(catalogs[catalog], component => component.group)).map(([group, members = []]) => {
		const title = names[group];
		if (!title) throw new Error(`no ${locale} name for the ${catalog} group "${group}"`);
		return {
			title,
			items: members.map(component => ({
				label: componentText(locale, component).title,
				href: href(locale, componentPath(component)),
				current: path === componentPath(component),
			})),
		};
	});
}
