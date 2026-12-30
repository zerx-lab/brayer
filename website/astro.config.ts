import { existsSync } from "node:fs";
import sitemap from "@astrojs/sitemap";
import { defineConfig, fontProviders } from "astro/config";
import { defaultLocale, locales } from "./src/i18n/locales";

// Where the site is served from, path included: canonical links, the sitemap
// and every internal link follow it.
const url = new URL(process.env.SITE_URL ?? "https://zerx-lab.github.io/brayer/");

export default defineConfig({
	site: url.origin,
	base: url.pathname,
	trailingSlash: "always",
	integrations: [
		sitemap({
			i18n: {
				defaultLocale,
				locales: Object.fromEntries(Object.entries(locales).map(([locale, { lang }]) => [locale, lang])),
			},
		}),
		{
			name: "brayer:gallery",
			hooks: {
				"astro:build:start": () => {
					if (!existsSync("public/gallery/index.html")) {
						throw new Error("public/gallery is missing: run `bun run gallery` first");
					}
				},
			},
		},
	],
	markdown: {
		shikiConfig: {
			themes: { light: "github-light-default", dark: "github-dark-default" },
			defaultColor: "light-dark()",
		},
	},
	fonts: [
		{
			provider: fontProviders.local(),
			name: "Geist",
			cssVariable: "--font-geist",
			fallbacks: ["sans-serif"],
			options: {
				variants: [
					{
						weight: "100 900",
						style: "normal",
						src: ["./node_modules/@fontsource-variable/geist/files/geist-latin-wght-normal.woff2"],
					},
				],
			},
		},
		{
			provider: fontProviders.local(),
			name: "Geist Mono",
			cssVariable: "--font-geist-mono",
			fallbacks: ["monospace"],
			options: {
				variants: [
					{
						weight: "100 900",
						style: "normal",
						src: ["./node_modules/@fontsource-variable/geist-mono/files/geist-mono-latin-wght-normal.woff2"],
					},
				],
			},
		},
	],
	// The logo and the example sources are read from the repository around it.
	vite: { server: { fs: { allow: [".."] } } },
});
