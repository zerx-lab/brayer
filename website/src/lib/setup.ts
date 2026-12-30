// What a reader's project needs to use Brayer. Everything comes from this
// repository's own files, so the guides cannot fall behind the code.
import { readFileSync } from "node:fs";
import { repository } from "./links";

const read = (path: string) => readFileSync(`../${path}`, "utf8");

function section(path: string, pattern: RegExp): string {
	const found = read(path).match(pattern)?.[1];
	if (!found) throw new Error(`${path} no longer has ${pattern}`);
	return found.trimEnd();
}

/** A file of the hello example, under the names of the reader's app. */
function fromHello(path: string): string {
	const text = read(`examples/hello/${path}`)
		// The reader's app starts without the example's scripts and tests.
		.replace(/^(\/\/!.*\n)+\n/, "")
		.replace(/\n#\[cfg\(test\)\][\s\S]*/, "")
		.replaceAll("com.zerx-lab.brayer.hello", "com.example.my-app")
		.replaceAll('title: "Brayer"', 'title: "My app"')
		.replaceAll("hello.css", "app.css")
		.replaceAll('class="hello"', 'class="app"')
		.replaceAll(".hello", ".app")
		.replaceAll('"hello"', '"my-app"')
		.replaceAll(/\bHello\b/g, "MyApp");
	const left = text.match(/.*hello.*/i);
	if (left) throw new Error(`examples/hello/${path}: the guide has no name for "${left[0].trim()}"`);
	return text;
}

// The tag of the last release: tools/release.ts sets the version and tags it.
export const tag = `v${section("Cargo.toml", /^version = "(.*)"$/m)}`;
const dependency = `[dependencies]\nbrayer = { git = "${repository}", tag = "${tag}" }`;

/** What goes in Cargo.toml. */
export const cargoToml = `${dependency}\n\n${section("Cargo.toml", /^(\[profile\.dev\]\n(?:\w.*\n)+)/m)}\n`;

export const toolchain = `[toolchain]\n${section("rust-toolchain.toml", /^(channel = .*)$/m)}\n`;

/** .cargo/config.toml, without the comments for this repository's maintainers. */
export const cargoConfig = read(".cargo/config.toml").replace(/^#.*\n/gm, "").trimStart();

/** The two files that make a Rust project a Brayer project, at a glance. */
export const overview = `# Cargo.toml\n${dependency}\n\n# rust-toolchain.toml\n${toolchain}`;

export const mainRs = fromHello("src/main.rs");
export const appCss = fromHello("src/hello.css");
