---
title: Building for each platform
description: Run one Rust code base on macOS, Windows, Linux, the web, iOS and Android. Commands, requirements and the graphics API used on each.
order: 6
---

Cargo alone builds a desktop app. The web, iOS and Android need extra packaging steps. There is no command-line tool for them yet, so you set them up yourself, following the example in the repository.

## Desktop

On macOS, Windows and Linux, run this in your project's folder:

```sh
cargo build --release
```

The executable is in `target/release`. Fonts and styles are compiled in, so it needs no other files.

On macOS you can also package it as an `.app`, into `target/bundle`:

```sh
cargo run --release -- bundle
```

## Web, iOS and Android

The gallery is the repository's full example, one code base for every platform. Clone the repository and build the gallery first, to check that you have the tools for each platform. The build script runs on [Bun](https://bun.sh):

```sh
git clone --branch release https://github.com/zerx-lab/brayer.git
cd brayer
bun install
bun run gallery web --run
bun run gallery ios --run
bun run gallery android --run
```

| Target | Requires | `--run` does |
| --- | --- | --- |
| Web | A browser with WebGPU | Serves the page locally |
| iOS | Xcode | Installs the app on the iPhone simulator |
| Android | Android SDK and NDK, a JDK, Python 3.11 or newer, `ANDROID_HOME` set | Installs the app on the connected device or emulator |

Without `--run` the script only builds, into `target/gallery`. Add `--release` for an optimized build; the web build always is one.

To package your own app, follow these files:

- [`tools/gallery.ts`](https://github.com/zerx-lab/brayer/blob/release/tools/gallery.ts) has the build steps for each platform.
- [`examples/gallery`](https://github.com/zerx-lab/brayer/tree/release/examples/gallery) has each platform's entry files, in `web`, `ios` and `android`.

## Graphics

The renderer uses each system's own graphics API:

| Platform | Graphics API |
| --- | --- |
| macOS, iOS | Metal |
| Windows | Direct3D 11, else Vulkan or OpenGL |
| Linux, Android | Vulkan or OpenGL, whichever the GPU draws better with |
| Web | WebGPU |

## On the web

- Browsers offer WebGPU only over HTTPS and on `localhost`.
- The app draws into a `<canvas>`. Search engines cannot read what is inside, so keep text that should be found in ordinary HTML around it.
- The WebAssembly module is large. Serve it compressed, and load it when it is needed rather than with the page.

## Narrow screens

A phone gets the same interface at another size. Adapt it with `@media (max-width: …)`, as the gallery does for its sidebar, and check it on the desktop with a script that sets the size:

```txt
size 390 844
wait 300
shot phone
```
