//! A counter on Brayer.
//!
//! `cargo run -p hello` opens the window; `cargo run -p hello -- shot` renders
//! `goldens/` without one.

use std::cell::Cell;

use brayer::{
	kit::{self, Button, Theme},
	prelude::*,
	sheet, theme,
};

struct Hello {
	doc: Document,
}

impl Doc for Hello {
	fn ui(&mut self) -> &mut Document {
		&mut self.doc
	}

	fn preferences(&mut self, system: Preferences) -> Preferences {
		Theme::follow(&mut self.doc, system)
	}
}

fn window() -> WindowOptions {
	WindowOptions {
		title: "Brayer".into(),
		size: Size::new(480.0, 320.0),
		..WindowOptions::default()
	}
}

#[brayer::app(
	name = "hello",
	id = "com.zerx-lab.brayer.hello",
	window = window,
	extensions = [kit::chrome::Chrome],
	goldens = "goldens",
	harness,
	crate = brayer::window,
	harness_crate = brayer::harness
)]
fn boot(_args: &[String], _mode: Mode) -> Result<Hello, String> {
	let mut doc = <Hello as App>::new_ui();
	kit::install(&mut doc, &[&theme::GEIST]);
	doc.add_style(sheet!("hello.css"));

	let (mut count, mut add) = (NodeId::default(), NodeId::default());
	let body = doc.body();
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
	Ok(Hello { doc })
}

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use brayer::harness::{Session, Viewport};

	use super::*;

	fn open(dark: bool) -> Session<Hello> {
		let mut session = Session::<Hello>::new(Vec::new()).expect("a GPU");
		let viewport = Viewport { width: 480.0, height: 320.0, scale: 1.0 };
		session
			.open("hello", PathBuf::new(), viewport, dark, "")
			.expect("boots");
		session
	}

	#[test]
	fn clicks_on_the_button_count_up() {
		let mut session = open(false);
		for _ in 0..3 {
			session.control("click \"#add\"").0.expect("clicks");
		}
		let doc = session.app().ui();
		let count = doc.get_element_by_id("count").expect("mounted");
		assert_eq!(doc.text_content(count), "3");
	}

	#[test]
	fn the_theme_follows_the_system() {
		assert_eq!(Theme::current(open(false).app().ui()), Theme::Light);
		assert_eq!(Theme::current(open(true).app().ui()), Theme::Dark);
	}
}
