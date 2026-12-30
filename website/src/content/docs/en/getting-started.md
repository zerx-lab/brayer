---
title: Getting started
description: Install the toolchain, run the Brayer examples and create your first native Rust app with a window, a style sheet and a button.
order: 1
---

Brayer is at version 0.1 and is not on crates.io yet. The simplest way to use it today is to work inside a clone of the repository, where the toolchain and the framework's pinned revisions are already set up.

## Before you start

- [rustup](https://rustup.rs). Brayer needs a nightly toolchain; the exact version is in `rust-toolchain.toml` and installs itself on the first build.
- Git, and the usual C toolchain of your system (Xcode Command Line Tools on macOS, Build Tools for Visual Studio on Windows).

## Run an example

```sh
git clone https://github.com/zerx-lab/brayer.git
cd brayer
cargo run -p hello
```

This opens a window with a counter. The first build compiles the framework too, so it takes a while; later builds only compile what changed.

The gallery is the larger example, with a trading screen and a page for each component:

```sh
cargo run -p gallery
cargo run -p gallery -- button
```

The second command opens the page of one component directly.

## Create an app

Every folder in `examples/` is part of the workspace. Add one with these three files.

`examples/my-app/Cargo.toml`:

```toml
[package]
name = "my-app"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
brayer.workspace = true
```

`examples/my-app/src/app.css`:

```css
.app {
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 16px;
	height: 100%;
	color: var(--t1);
}
```

`examples/my-app/src/main.rs`:

```rust
use brayer::{
	kit::{self, Button, Theme},
	prelude::*,
	sheet, theme,
};

struct MyApp {
	doc: Document,
}

impl Doc for MyApp {
	fn ui(&mut self) -> &mut Document {
		&mut self.doc
	}

	fn preferences(&mut self, system: Preferences) -> Preferences {
		Theme::follow(&mut self.doc, system)
	}
}

fn window() -> WindowOptions {
	WindowOptions {
		title: "My app".into(),
		size: Size::new(480.0, 320.0),
		..WindowOptions::default()
	}
}

#[brayer::app(
	name = "my-app",
	id = "com.example.my-app",
	window = window,
	extensions = [kit::chrome::Chrome],
	harness,
	crate = brayer::window,
	harness_crate = brayer::harness
)]
fn boot(_args: &[String], _mode: Mode) -> Result<MyApp, String> {
	let mut doc = <MyApp as App>::new_ui();
	kit::install(&mut doc, &[&theme::GEIST]);
	doc.add_style(sheet!("app.css"));

	let mut save = NodeId::default();
	let body = doc.body();
	ui!(retain &mut doc, body =>
		<main class="app">
			<p>"Nothing saved yet"</p>
			<button ref={&mut save}></button>
		</main>
	);
	Button::default().label("Save").accent(true).mount_into(&mut doc, save);

	Ok(MyApp { doc })
}
```

Then run it:

```sh
cargo run -p my-app
```

## What the pieces do

- `MyApp` owns the `Document`, the tree of elements the window shows. The `Doc` trait hands it to the framework.
- `preferences` runs at start and whenever the system's settings change. `Theme::follow` switches between light and dark there.
- `kit::install` adds the components' style sheets and the theme.
- `#[brayer::app]` generates `main`, the window and the command line, including [offscreen screenshots](../testing/).

## Use Brayer from another workspace

An app outside the repository needs more than the dependency. Copy these from the repository:

- the `[patch.crates-io]` table in `Cargo.toml`: Cargo only reads patches from the root workspace,
- `rust-toolchain.toml`, for the nightly version the framework is built with,
- `.cargo/config.toml`, for the build settings the framework needs.

## Next

[Build an interface](../interface/) with the `ui!` macro, events and components.
