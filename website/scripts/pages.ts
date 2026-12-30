// The build Cloudflare Pages runs on every push, on an image without Rust:
//
//   bun run pages
import { $ } from "bun";
import { homedir } from "node:os";
import { join } from "node:path";

if (!Bun.which("rustup")) {
	// The toolchain itself is the one rust-toolchain.toml names.
	await $`curl --proto =https --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none`;
	process.env.PATH = `${join(homedir(), ".cargo/bin")}:${process.env.PATH}`;
}
await $`bun run gallery`.env(process.env);
await $`bun run build`.env(process.env);
