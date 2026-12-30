<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/logo-dark.svg">
    <img src="assets/logo/logo.svg" alt="Brayer" height="72">
  </picture>
</h1>

**Native UI framework for Rust**

Write interfaces with a DOM and CSS, drawn straight by the GPU. No embedded browser.

[Website and docs](https://brayer.pages.dev) · [简体中文](README.zh-CN.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-2f62f0)](LICENSE)
[![Rust: nightly](https://img.shields.io/badge/rust-nightly-2f62f0)](rust-toolchain.toml)

</div>

## Features

- **Familiar to write**: a JSX-like `ui!` macro for structure, standard CSS for style.
- **Drawn by the GPU**: Metal, Direct3D 11, Vulkan, OpenGL or WebGPU, depending on the platform.
- **Components and themes included**: buttons, forms, menus, dialogs, tables and more, in light and dark themes that follow the system.
- **Tests without a window**: scripts drive the app, check its state and take screenshots. No display needed.
- **One dependency**: your app depends only on the `brayer` crate.

## Quick start

You need [rustup](https://rustup.rs). There is no need to clone this repository; add Brayer to your project's `Cargo.toml`:

```toml
[dependencies]
brayer = { git = "https://github.com/zerx-lab/brayer", tag = "v0.1.1" }
```

Then copy that version's [`rust-toolchain.toml`](https://github.com/zerx-lab/brayer/blob/release/rust-toolchain.toml) and [`.cargo/config.toml`](https://github.com/zerx-lab/brayer/blob/release/.cargo/config.toml) to the same paths in your project. The right nightly installs itself. To update, change `tag`; [Releases](https://github.com/zerx-lab/brayer/releases) lists what changed in each version.

The [docs](https://brayer.pages.dev/docs/) have the full code for a first window.

If you write code with AI, install the Brayer skill first. It contains the development rules, the docs and the component code, and is [updated with each version](https://brayer.pages.dev/docs/ai/):

```sh
npx skills add zerx-lab/brayer --skill brayer
```

To run the example in this repository:

```sh
cargo run -p hello           # open the example window
cargo run -p hello -- shot   # render without a window, screenshots go to target/shots
```

## Gallery

[`examples/gallery`](examples/gallery) is a complete app: a trading screen that updates live, plus a page for each StencilKit component. Desktop, web, iOS and Android share the same code.

```sh
cargo run -p gallery             # macOS, Windows, Linux
bun run gallery web --run        # build and open on a local server; the browser needs WebGPU
bun run gallery ios --run        # install on an iPhone simulator; needs Xcode
bun run gallery android --run    # install on a connected device or emulator; needs the Android SDK, NDK, JDK and Python 3.11+
```

Without `--run`, the `bun` commands only build; the output is in `target/gallery`. Add a page name to open that page directly, as in `cargo run -p gallery -- button`; on the web, use `#button`.

## Example

The core of a counter. The full version is in [`examples/hello`](examples/hello/src/main.rs):

```rust
ui!(retain &mut doc, body =>
    <main class="hello">
        <h1>"Brayer"</h1>
        <p id="count" ref={&mut count}>"0"</p>
        <button id="add" ref={&mut add}></button>
    </main>
);

Button::default()
    .label("Add one")
    .accent(true)
    .mount_into(&mut doc, add);

let clicks = Cell::new(0_u32);
doc.on(add, EventKind::Click, move |doc, _| {
    clicks.set(clicks.get() + 1);
    doc.set_text(count, &clicks.get().to_string());
});
```

## Repository layout

| Path | Contents |
| --- | --- |
| [`crates/brayer`](crates/brayer) | The framework's entry point and the only crate an app depends on |
| [`crates/base`](crates/base) | Unstyled components: behavior, focus and accessibility only; your app's CSS decides how they look |
| [`examples/hello`](examples/hello) | A minimal app |
| [`examples/gallery`](examples/gallery) | The component gallery |
| [`tools`](tools) | Scripts that sync the framework version and package apps for each platform |
| [`website`](website) | The website and docs |

## Relationship to StencilKit

Brayer builds on [StencilKit](https://github.com/stencil-hq/tern) by Stencil Labs. zerx-lab maintains it independently; it is not an official Stencil Labs project.

Changes to the framework's source live in [`zerx-lab/tern`](https://github.com/zerx-lab/tern) and are submitted upstream as pull requests. So far they mainly improve startup time and idle memory use on macOS.

## License

[MIT](LICENSE). When you ship an app, include the framework's [third-party notices](https://github.com/zerx-lab/tern/blob/main/THIRD-PARTY-NOTICES.txt).
