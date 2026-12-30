# Getting started

> Set up Cargo.toml, open your first native Rust window, read the code, then change the interface yourself.

By the end of this page you have a Brayer project of your own and have added a button to it. You don't need to clone the Brayer repository.

## Before you start

- Install [rustup](https://rustup.rs). Brayer needs a specific nightly toolchain. Once your project names it, it installs itself on the first build and leaves the Rust version of your other projects alone.
- Install your system's C toolchain: Xcode Command Line Tools on macOS, Build Tools for Visual Studio on Windows, `build-essential` or its equivalent on Linux.

## Create a project

```sh
cargo new my-app
cd my-app
```

**1. `Cargo.toml`**: replace `[dependencies]` at the end with this.

```toml
[dependencies]
brayer = { git = "https://github.com/zerx-lab/brayer", tag = "v0.1.1" }

[profile.dev]
opt-level = 1
debug = false
```

**2. `rust-toolchain.toml`**: create it in the project's root to name the nightly version.

```toml
[toolchain]
channel = "nightly-2026-12-13"
```

**3. `.cargo/config.toml`**: create it in the project's root for each platform's compiler options.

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

**4. `src/main.rs`**: replace all of it with this code.

```rust
use std::cell::Cell;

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
	goldens = "goldens",
	harness,
	crate = brayer::window,
	harness_crate = brayer::harness
)]
fn boot(_args: &[String], _mode: Mode) -> Result<MyApp, String> {
	let mut doc = <MyApp as App>::new_ui();
	kit::install(&mut doc, &[&theme::GEIST]);
	doc.add_style(sheet!("app.css"));

	let (mut count, mut add) = (NodeId::default(), NodeId::default());
	let body = doc.body();
	ui!(retain &mut doc, body =>
		<main class="app">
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
	Ok(MyApp { doc })
}
```

**5. `src/app.css`**: create it for the styles.

```css
.app {
	display: flex;
	flex-direction: column;
	align-items: center;
	justify-content: center;
	gap: 16px;
	height: 100%;
	color: var(--t1);
}

.app h1 {
	margin: 0;
	font-size: 20px;
}

.app p {
	margin: 0;
	font-size: 48px;
	line-height: 1;
	font-variant-numeric: tabular-nums;
}
```

Then run it:

```sh
cargo run
```

This opens a window with a counter. The first build downloads and compiles the whole framework, which takes a few minutes. Later builds only compile what changed.

To make the app yours, change `name`, `id` and the window's `title` in `main.rs`. The `id` identifies your app and is usually a domain name in reverse.

## Read the code

The parts of `src/main.rs`:

- `MyApp` owns the `Document`, the tree of elements the window shows. The `Doc` trait hands it to the framework. Your app's own data goes in this struct too.
- `preferences` runs at start and whenever the system's settings change. `Theme::follow` switches between light and dark there.
- `window` sets the window's title and first size.
- `#[brayer::app]` generates `main` and the command line. `boot` runs once at start and creates the interface.
- `kit::install` adds the components' styles and the theme. `add_style` adds your own styles.
- `ui!` creates elements. `ref` stores an element's id, which you then use to mount a component, listen for events or change text.

## Make a change

Give the counter a reset button. Both buttons share one count, so it goes in an `Rc`. First change the import at the top of `main.rs`:

```rust
use std::{cell::Cell, rc::Rc};
```

Then, in `boot`, replace everything from `let (mut count, mut add)` up to `Ok(MyApp { doc })` with this:

```rust
let (mut count, mut add) = (NodeId::default(), NodeId::default());
let mut reset = NodeId::default();
let body = doc.body();
ui!(retain &mut doc, body =>
	<main class="app">
		<h1>"Brayer"</h1>
		<p id="count" ref={&mut count}>"0"</p>
		<button id="add" ref={&mut add}></button>
		<button id="reset" ref={&mut reset}></button>
	</main>
);
Button::default()
	.label("Add one")
	.accent(true)
	.mount_into(&mut doc, add);
Button::default().label("Reset").mount_into(&mut doc, reset);

let clicks = Rc::new(Cell::new(0_u32));
doc.on(add, EventKind::Click, {
	let clicks = clicks.clone();
	move |doc, _| {
		clicks.set(clicks.get() + 1);
		doc.set_text(count, &clicks.get().to_string());
	}
});
doc.on(reset, EventKind::Click, move |doc, _| {
	clicks.set(0);
	doc.set_text(count, "0");
});
```

Run `cargo run` again. Click Add one a few times, then Reset: the number goes back to 0.

## Everyday commands

| Command | Does |
| --- | --- |
| `cargo run` | Compiles the app and opens its window |
| `cargo test` | Runs the tests, without a window |
| `cargo run -- shot` | Takes the screenshots scripted in `goldens/`, see [Testing without a window](testing.md) |
| `cargo build --release` | Builds an optimized executable |

You don't have to recompile to try out styles: [update the CSS of the open window](styling.md#change-styles-without-recompiling).

## If something goes wrong

- **`#![feature] may not be used on the stable release channel`**: the build did not use the nightly toolchain. Check that `rust-toolchain.toml` is in the project's root and that your `cargo` comes from rustup.
- **The download is slow or fails**: see [Downloading the source](dependencies.md#downloading-the-source).

## Next

- [Build an interface](interface.md) with the `ui!` macro, events and components.
- [Dependencies and updates](dependencies.md): add Brayer to an existing project, or move to a newer version.
- [Components](../index.md): see every component live, with its code.
