import { existsSync, readFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { type Locale, locales } from "../i18n";

const wasm = "public/gallery/pkg/gallery_bg.wasm";

/** What a demo downloads, compressed, in MB; unknown until `bun run gallery`. */
const megabytes = existsSync(wasm) ? gzipSync(readFileSync(wasm)).length / 1e6 : undefined;

export function demoSize(locale: Locale): string | undefined {
	return megabytes?.toLocaleString(locales[locale].lang, {
		style: "unit",
		unit: "megabyte",
		maximumFractionDigits: 0,
	});
}
