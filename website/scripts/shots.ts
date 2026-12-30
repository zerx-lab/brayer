// Renders the site's screenshots with the framework itself, without a window:
//
//   bun run shots
//
// Writes src/assets/shots/<name>-<light|dark>.webp, which are committed: they
// need a GPU, which CI machines may not have.
import { $ } from "bun";
import { mkdir, mkdtemp, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import sharp from "sharp";
import { catalogOf, components } from "../src/lib/gallery";

const root = join(import.meta.dir, "../..");
const out = join(import.meta.dir, "../src/assets/shots");
const work = await mkdtemp(join(tmpdir(), "brayer-shots-"));

/**
 * What to do on a page whose component shows only once it is used, for a second
 * shot, <name>-used: cards show it. A demo starts from the first, which must
 * look as the demo does. Not the kit's popover: it opens a window of its own,
 * which has no panel offscreen.
 */
const use: Record<string, string> = {
	"base-dialog": 'click "#view .stage button"',
	"base-alert-dialog": 'click "#view .stage button"',
	"base-sheet": 'click "#view .stage button"',
	"base-popup": 'click "#view .stage button"',
	"base-hover-card": 'hover "#view .stage a"\nwait 700',
	"base-tooltip": 'hover "#view .stage button"\nwait 600',
	"base-popover": 'click "#view .stage button"',
	"base-select": 'click "#view .stage button"',
	"base-combobox": 'click "#view .stage input"\ntype "li"',
	"base-toast": 'click "#view .stage button"',
	"base-color-picker": 'click "#view .stage button"',
	"base-nav-stack": 'click "#view .stage button"',
	"base-calendar": 'click "#view .stage [aria-label=\'August 20, 2026\']"',
	"base-date-picker": 'click "#view .stage button"',
	menu: 'click "#view .stage button"',
	dialog: 'click "#view .stage button"',
	toast: 'click "#view .stage button"',
};

const scenarios: Record<string, Record<string, string>> = {
	hello: {
		counter: 'size 480 320 2\nclick "#add"\nclick "#add"\nclick "#add"\nhover "#count"\nwait 300\nshot counter\n',
	},
	gallery: {
		// The sizes of the site's demo frames at their widest: a larger picture
		// would be scaled down, and its text smaller than the demo's.
		stocks: "size 1200 750 2\nwait 1500\nshot stocks\n",
		"stocks-phone": "size 390 844 2\nwait 1500\nshot stocks-phone\n",
		...Object.fromEntries(
			components.map(component => {
				const { id } = component;
				const library = catalogOf(component) === "base" ? "base" : "kit";
				return [
					id,
					`size 1440 900 2
click "#library-${library}"
wait 100
click "#nav-${id}"
wait 200
click "#collapse"
wait 400
size 914 571 2
wait 3000
shot ${id}
${use[id] ? `${use[id]}\nwait 400\nshot ${id}-used\n` : ""}`,
				];
			}),
		),
	},
};

try {
	const shots = join(work, "out");
	for (const [app, scripts] of Object.entries(scenarios)) {
		const dir = join(work, app);
		for (const [name, script] of Object.entries(scripts)) await Bun.write(join(dir, `${name}.txt`), script);
		await $`cargo run --quiet -p ${app} -- shot ${dir} --out ${shots} --flat --theme both`.cwd(root);
	}
	await rm(out, { recursive: true, force: true });
	await mkdir(out, { recursive: true });
	for (const file of await readdir(shots)) {
		if (!file.endsWith(".png")) continue;
		const name = basename(file, ".png");
		const to = name.endsWith("-dark") ? name : `${name}-light`;
		await sharp(join(shots, file)).webp({ quality: 92, effort: 6 }).toFile(join(out, `${to}.webp`));
	}
	console.log(out);
} finally {
	await rm(work, { recursive: true, force: true });
}
