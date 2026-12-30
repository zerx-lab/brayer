import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import mdx from "@astrojs/mdx";
import sitemap from "@astrojs/sitemap";
import { defineConfig, fontProviders } from "astro/config";
import { defaultLocale, locales } from "./src/i18n/locales";
import { changedRules } from "./src/lib/framework";

// Where the site is served from, path included: canonical links, the sitemap
// and every internal link follow it.
const url = new URL(process.env.SITE_URL ?? "https://brayer.pages.dev/");

const pagesDir = fileURLToPath(new URL("../examples/gallery/src/pages/", import.meta.url));
const galleryPages = readdirSync(pagesDir).map(file => join(pagesDir, file));

export default defineConfig({
	site: url.origin,
	base: url.pathname,
	trailingSlash: "always",
	integrations: [
		mdx(),
		sitemap({
			i18n: {
				defaultLocale,
				locales: Object.fromEntries(Object.entries(locales).map(([locale, { lang }]) => [locale, lang])),
			},
		}),
		{
			name: "brayer:gallery",
			hooks: {
				// src/lib/gallery.ts reads these once, unseen by Vite: a change
				// restarts the server. Astro only compares changed files with
				// this list, so the ones outside the root are watched below.
				"astro:config:setup": ({ addWatchFile }) => {
					for (const file of galleryPages) addWatchFile(file);
				},
				"astro:server:setup": ({ server }) => {
					server.watcher.add(galleryPages);
					// Astro lets browsers keep a picture for a year, but here its
					// address stays the same when `bun run shots` replaces it.
					server.middlewares.use((request, response, next) => {
						if (request.url?.includes("/_image")) {
							const writeHead = response.writeHead.bind(response);
							response.writeHead = ((status: number, headers?: object) =>
								writeHead(status, { ...headers, "cache-control": "no-cache" })) as typeof response.writeHead;
						}
						next();
					});
				},
				"astro:build:start": () => {
					if (!existsSync("public/gallery/index.html")) {
						throw new Error("public/gallery is missing: run `bun run gallery` first");
					}
					// The AI guide restates these rules by hand.
					const changed = changedRules();
					if (changed.length > 0) {
						throw new Error(`the framework changed ${changed.join(", ")}: run \`bun run rules\` and update the AI guide`);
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
