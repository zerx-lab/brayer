import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";
import { z } from "astro/zod";

export const collections = {
	/** Guides: <locale>/<slug>.md, or .mdx, the same slugs in every language. */
	docs: defineCollection({
		loader: glob({ pattern: "*/*.{md,mdx}", base: "./src/content/docs" }),
		schema: z.object({
			title: z.string(),
			description: z.string(),
			order: z.number(),
		}),
	}),
};
