---
title: Testing without a window
description: Click, type and take screenshots of a native Rust app from a script, offscreen and in both themes, then assert on its state with cargo test.
order: 5
---

Every Brayer app can run offscreen. A script drives it like a user would and takes pictures. It needs a GPU or a software graphics driver, but no display.

## Take screenshots

Scripts are text files with one command per line. This one drives the counter from [Getting started](../getting-started/). Save it as `goldens/counter.txt` in your project:

```txt
# Three clicks count to three.
shot start
click "#add"
click "#add"
click "#add"
hover "#count"
wait 300
shot counted
```

Run all scripts of an app with `shot`:

```sh
cargo run -- shot
cargo run -- shot --theme both
```

The pictures go to `target/shots`, each with a JSON file of the layout. `--theme both` renders each script in light and in dark.

`goldens = "goldens"` in `#[brayer::app(…)]` names the folder of the scripts. You can also pass a file: `shot path/to/script.txt`.

## Common commands

| Command | Does |
| --- | --- |
| `size 390 844` | Resizes the window, here to a phone's size |
| `click "#add"` | Clicks an element, found by a CSS selector |
| `hover "#count"` | Moves the pointer over an element |
| `type "hello"` | Types text into the focused field |
| `key Escape` | Presses a key |
| `wait 300` | Lets 300 ms pass, without really waiting |
| `shot name` | Takes a picture |

`cargo run -- help dev` prints the harness's own help.

## Assert in `cargo test`

`Session` runs the same commands from a test and lets you read the document. Put tests in a `#[cfg(test)] mod tests { … }` at the end of `main.rs` and run them with `cargo test`:

```rust
use std::path::PathBuf;

use brayer::harness::{Session, Viewport};

use super::*;

#[test]
fn clicks_on_the_button_count_up() {
	let mut session = Session::<MyApp>::new(Vec::new()).expect("a GPU");
	let viewport = Viewport { width: 480.0, height: 320.0, scale: 1.0 };
	session
		.open("my-app", PathBuf::new(), viewport, false, "")
		.expect("boots");

	for _ in 0..3 {
		session.control("click \"#add\"").0.expect("clicks");
	}

	let doc = session.app().ui();
	let count = doc.get_element_by_id("count").expect("mounted");
	assert_eq!(doc.text_content(count), "3");
}
```

The `false` in `open` is the theme: pass `true` for dark.

## Next

[Build the app](../platforms/) for the desktop, the web and phones.
