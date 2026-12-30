import { existsSync, statSync } from "node:fs";
import { type Locale, locales } from "../i18n";

const wasm = "public/gallery/pkg/gallery_bg.wasm.gzip";

/** What a demo downloads, compressed, in MB; unknown until `bun run gallery`. */
const megabytes = existsSync(wasm) ? statSync(wasm).size / 1e6 : undefined;

export function demoSize(locale: Locale): string | undefined {
	return megabytes?.toLocaleString(locales[locale].lang, {
		style: "unit",
		unit: "megabyte",
		maximumFractionDigits: 0,
	});
}
