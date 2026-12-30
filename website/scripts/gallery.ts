// Builds the gallery for the web and puts it under public/gallery, where the
// site's live demos load it from:
//
//   bun run gallery
import { $ } from "bun";
import { cp, rm } from "node:fs/promises";
import { join } from "node:path";

const root = join(import.meta.dir, "../..");
const built = join(root, "target/gallery/web");
const out = join(import.meta.dir, "../public/gallery");

await $`bun tools/gallery.ts web`.cwd(root);
await rm(out, { recursive: true, force: true });
await cp(built, out, { recursive: true });

// Only ever shown inside the site's pages, which are what search should list.
const index = join(out, "index.html");
const html = await Bun.file(index).text();
await Bun.write(index, html.replace('<meta charset="utf-8">', '$&\n\t<meta name="robots" content="noindex">'));
console.log(out);
