# Dependencies and updates

> Add Brayer to an existing Rust project, move to a newer version, and build offline or behind a proxy.

Brayer is not on crates.io yet, so projects refer to it by its Git address and name a version with `tag`. Brayer's code stays the same until you change the `tag`, even if you run `cargo update`.

## Add it to an existing project

**1. `Cargo.toml`**: add Brayer.

```toml
[dependencies]
brayer = { git = "https://github.com/zerx-lab/brayer", tag = "v0.1.2" }

[profile.dev]
opt-level = 1
debug = false
```

`[profile.dev]` is a suggestion: a little optimization keeps the interface smooth in debug builds. In a workspace, `[dependencies]` goes to the crate that uses Brayer and `[profile.dev]` to the root `Cargo.toml`.

**2. `rust-toolchain.toml`**, in the project's root: name the nightly version. The whole project then compiles with it.

```toml
[toolchain]
channel = "nightly-2026-12-13"
```

**3. `.cargo/config.toml`**, in the project's root: set each platform's compiler options.

```toml
[target.'cfg(all(windows, target_env = "msvc"))']
rustflags = [
	"-C", "target-feature=+crt-static",
	"-C", "link-arg=/STACK:8388608",
]

[target.'cfg(target_arch = "wasm32")']
rustflags = ["-C", "target-feature=+simd128"]

[env]
MACOSX_DEPLOYMENT_TARGET = "11.0"
```

- Windows: an 8 MiB stack, so that a deeply nested interface does not overflow it. The C runtime is linked in, so your users don't have to install it.
- Web: SIMD instructions are on.
- macOS: the app runs on macOS 11 and newer.

Then put [the code from Getting started](getting-started.md#create-a-project) in `main.rs` to open your first window.

## Move to a newer version

This page always names the latest version. [GitHub Releases](https://github.com/zerx-lab/brayer/releases) lists what changed in each one. To hear about new versions, choose Watch → Custom → Releases there.

To update:

1. Change the `tag` in `Cargo.toml` to the new version. The framework moves along with it.
2. Compare your `rust-toolchain.toml` and `.cargo/config.toml` with the ones above and update what differs.
3. If you installed the [skill for coding agents](../../SKILL.md), install it again: `npx skills add zerx-lab/brayer --skill brayer`.
4. Run `cargo test` to check your app, then commit `Cargo.toml` and `Cargo.lock`.

If the new version causes trouble, change the `tag` back.

Before 1.0, a new middle number, such as 0.1 to 0.2, means the API changed and your code may need changes too. If only the last number is new, you can update as is.

## Downloading the source

On the first build, Cargo downloads Brayer and the framework from GitHub, and the other dependencies from crates.io. It keeps them in `~/.cargo`, so each version is downloaded once and shared by all your projects. An update downloads only what changed, and if the framework is the same, it is not compiled again.

If `git clone` works but Cargo's download fails, Cargo is usually missing the proxy or credentials you set up for Git. Have it download with your system's Git instead, in `~/.cargo/config.toml`:

```toml
[net]
git-fetch-with-cli = true
```

## Building offline

Download every dependency while you have a connection. After that you can build without one:

```sh
cargo fetch
cargo build --offline
```

`cargo vendor` does not work at the moment: its copy of the framework lacks the font files and does not compile.

## Next

[Build an interface](interface.md) with the `ui!` macro, events and components.
