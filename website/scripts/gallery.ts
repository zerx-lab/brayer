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

// Cloudflare Pages takes files of up to 25 MiB, which the module exceeds: it is
// served compressed and the page unpacks it. Not named .gz, which some servers
// answer with a Content-Encoding, so that the browser would unpack it first.
const wasm = join(out, "pkg/gallery_bg.wasm");
await Bun.write(`${wasm}.gzip`, Bun.gzipSync(await Bun.file(wasm).bytes(), { level: 9 }));
await rm(wasm);

const index = join(out, "index.html");
let html = await Bun.file(index).text();
function replace(from: string, to: string) {
	if (!html.includes(from)) throw new Error(`examples/gallery/web/index.html has no ${from}`);
	html = html.replace(from, () => to);
}
// Only ever shown inside the site's pages, which are what search should list.
replace('<meta charset="utf-8">', '<meta charset="utf-8">\n\t<meta name="robots" content="noindex">');
replace('href="pkg/gallery_bg.wasm"', 'href="pkg/gallery_bg.wasm.gzip"');
replace(
	"await init();",
	`const packed = await fetch("pkg/gallery_bg.wasm.gzip");
				if (!packed.ok) throw new Error(\`the module answered \${packed.status}\`);
				const module = packed.body.pipeThrough(new DecompressionStream("gzip"));
				await init({ module_or_path: new Response(module, { headers: { "Content-Type": "application/wasm" } }) });`,
);
await Bun.write(index, html);
console.log(out);
