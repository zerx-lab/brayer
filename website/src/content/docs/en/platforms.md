---
title: Building for each platform
description: Run one Rust code base on macOS, Windows, Linux, the web, iOS and Android. Commands, requirements and the graphics API used on each.
order: 5
---

The gallery is one code base for every platform. Its build script, `tools/gallery.ts`, is the working example for packaging your own app.

## Desktop

On macOS, Windows and Linux, Cargo does the whole build:

```sh
cargo run -p gallery
cargo build -p gallery --release
```

## Web, iOS and Android

These builds use [Bun](https://bun.sh) for the build script. Run `bun install` once, then:

```sh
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
