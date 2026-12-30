//! The Brayer gallery: a live stocks app, Brayer's unstyled components and
//! every StencilKit component, the same code on macOS, Windows, Linux, the web,
//! iOS and Android.
//!
//! The first argument names the page to open (`gallery button`), and
//! `no-sidebar` after it starts with the sidebar hidden. The web page passes
//! its address's `#fragment`, and `no-sidebar` for `?sidebar=closed`.

#[cfg(target_arch = "wasm32")]
mod fonts;
mod pages;
mod shell;
mod stocks;

use brayer::{
	kit,
	prelude::*,
	sheet, theme,
};

pub struct Gallery {
	doc:   Document,
	#[cfg(target_arch = "wasm32")]
	fonts: fonts::Fonts,
}

impl Doc for Gallery {
	fn ui(&mut self) -> &mut Document {
		&mut self.doc
	}

	fn preferences(&mut self, system: Preferences) -> Preferences {
		shell::follow_system(&mut self.doc, system.dark);
		system
	}

	#[cfg(target_arch = "wasm32")]
	fn waker(&mut self, wake: brayer::window::Wake) {
		self.fonts.set_wake(wake);
	}

	#[cfg(target_arch = "wasm32")]
	fn refresh(&mut self) {
		self.fonts.land(&mut self.doc);
	}
}

fn window() -> WindowOptions {
	WindowOptions {
		title: "Brayer Gallery".into(),
		size: Size::new(1440.0, 900.0),
		min_size: Size::new(360.0, 480.0),
		..WindowOptions::default()
	}
}

#[brayer::app(
	name = "gallery",
	id = "com.zerxlab.brayer.gallery",
	display_name = "Brayer Gallery",
	window = window,
	extensions = [kit::chrome::Chrome],
	goldens = "goldens",
	harness,
	crate = brayer::window,
	harness_crate = brayer::harness
)]
pub fn boot(args: &[String], _mode: Mode) -> Result<Gallery, String> {
	let mut doc = <Gallery as App>::new_ui();
	kit::install(&mut doc, &[&theme::GEIST]);
	doc.add_style(sheet!("gallery.css"));
	doc.add_style(sheet!("base.css"));
	let page = args.first().map_or("", String::as_str);
	shell::mount(&mut doc, page);
	if args.get(1).is_some_and(|arg| arg == "no-sidebar") {
		shell::hide_sidebar(&mut doc);
	}
	Ok(Gallery {
		#[cfg(target_arch = "wasm32")]
		fonts: fonts::Fonts::install(&mut doc),
		doc,
	})
}

/// The entry point `NativeActivity` calls on a thread of its own.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(activity: brayer::android::AndroidApp) {
	brayer::android::init(activity, c"gallery");
	let _ = main();
}

#[cfg(test)]
mod tests {
	use std::path::PathBuf;

	use brayer::{
		harness::{Session, Viewport},
		kit::Theme,
	};

	use super::*;

	fn open(page: &str, width: f32) -> Session<Gallery> {
		open_with(&[page], width)
	}

	fn open_with(args: &[&str], width: f32) -> Session<Gallery> {
		let args = args.iter().map(|&arg| arg.to_owned()).collect();
		let mut session = Session::<Gallery>::new(args).expect("a GPU");
		let viewport = Viewport { width, height: 900.0, scale: 1.0 };
		session
			.open("gallery", PathBuf::new(), viewport, false, "")
			.expect("boots");
		session
	}

	fn run(session: &mut Session<Gallery>, commands: &[&str]) {
		for command in commands {
			session.control(command).0.expect(command);
		}
	}

	fn text(session: &mut Session<Gallery>, id: &str) -> String {
		let doc = session.app().ui();
		let node = doc.get_element_by_id(id).expect(id);
		doc.text_content(node)
	}

	#[test]
	fn every_page_opens_from_the_sidebar() {
		let mut session = open("", 1440.0);
		for page in pages::PAGES {
			let library = if page.is_base() { "base" } else { "kit" };
			run(&mut session, &[
				&format!("click \"#library-{library}\""),
				"wait 50",
				&format!("click \"#nav-{}\"", page.id),
				"wait 50",
			]);
			assert_eq!(text(&mut session, "crumb-page"), page.title);
			let doc = session.app().ui();
			let view = doc.get_element_by_id("view").expect("view");
			assert_eq!(doc.children(view).len(), 1, "{} replaces the last page", page.id);
		}
	}

	#[test]
	fn a_preview_starts_without_the_sidebar_and_can_show_it() {
		let mut session = open_with(&["base-select", "no-sidebar"], 914.0);
		let hidden = |session: &mut Session<Gallery>| {
			let doc = session.app().ui();
			let app = doc.get_element_by_id("app").expect("app");
			doc.has_class(app, "nav-closed")
		};
		assert_eq!(text(&mut session, "crumb-page"), "Select");
		assert!(hidden(&mut session));
		run(&mut session, &["click \"#menu\"", "wait 50"]);
		assert!(!hidden(&mut session));
	}

	#[test]
	fn an_unknown_page_opens_the_first() {
		let mut session = open("no-such-page", 1440.0);
		assert_eq!(text(&mut session, "crumb-page"), pages::PAGES[0].title);
	}

	#[test]
	fn choosing_a_stock_shows_its_quote_and_trades_keep_coming() {
		let mut session = open("stocks", 1440.0);
		run(&mut session, &["click \"#stock-KLPW\""]);
		assert!(text(&mut session, "quote-symbol").starts_with("KLPW"));
		let before = text(&mut session, "clock");
		run(&mut session, &["wait 1500"]);
		assert_ne!(text(&mut session, "clock"), before);
	}

	#[test]
	fn a_pinned_theme_ignores_the_system() {
		let mut session = open("button", 1440.0);
		run(&mut session, &["click \"#theme [aria-label=Dark]\""]);
		assert_eq!(Theme::current(session.app().ui()), Theme::Dark);
		shell::follow_system(session.app().ui(), false);
		assert_eq!(Theme::current(session.app().ui()), Theme::Dark);
		run(&mut session, &["click \"#theme [aria-label=System]\""]);
		assert_eq!(Theme::current(session.app().ui()), Theme::Light);
	}

	#[test]
	fn on_a_phone_the_sidebar_is_a_drawer_that_closes_on_a_choice() {
		let mut session = open("button", 390.0);
		let drawer_open = |session: &mut Session<Gallery>| {
			let doc = session.app().ui();
			let app = doc.get_element_by_id("app").expect("app");
			doc.has_class(app, "nav-open")
		};
		run(&mut session, &["click \"#menu\"", "wait 400"]);
		assert!(drawer_open(&mut session));
		run(&mut session, &["click \"#nav-switch\"", "wait 400"]);
		assert!(!drawer_open(&mut session));
		assert_eq!(text(&mut session, "crumb-page"), "Switch");
	}
}
