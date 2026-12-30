# Menu

> Actions under a button or a menu bar

```rust
use brayer::kit::{Button, Menu, MenuBar, MenuItem};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/actions.rs#L88. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// The demo menu; a choice shows in `out`.
fn file_menu(out: NodeId) -> Menu {
	let say = move |text: &'static str| move |doc: &mut Document| doc.set_text(out, text);
	Menu::default().label("File").items([
		MenuItem::section("File"),
		MenuItem::new("New").lead(Icon::Plus).keys("⌘N").on_click(say("New")),
		MenuItem::new("Duplicate").lead(Icon::Copy).keys("⌘D").on_click(say("Duplicate")),
		MenuItem::submenu("Export", vec![
			MenuItem::new("PNG").on_click(say("Export as PNG")),
			MenuItem::new("PDF").on_click(say("Export as PDF")),
			MenuItem::new("SVG").disabled(true),
		])
		.lead(Icon::Download),
		MenuItem::separator(),
		MenuItem::new("Show grid").checked(true).on_click(say("Show grid")),
		MenuItem::new("Delete").lead(Icon::Trash).danger().on_click(say("Delete")),
	])
}

fn view_menu(out: NodeId) -> Menu {
	let say = move |text: &'static str| move |doc: &mut Document| doc.set_text(out, text);
	Menu::default().label("View").items([
		MenuItem::new("Zoom in").lead(Icon::ZoomIn).keys("⌘+").on_click(say("Zoom in")),
		MenuItem::new("Zoom out").lead(Icon::ZoomOut).keys("⌘-").on_click(say("Zoom out")),
		MenuItem::new("Full screen").lead(Icon::FullScreen).on_click(say("Full screen")),
	])
}

pub fn menu(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Under a button");
	let open = doc.mount_component::<Button>(
		stage,
		Button::default().label("Open menu").icon(Some(Icon::Chev)),
	);
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on(open, EventKind::Click, move |doc, _| {
		file_menu(out).open_below(doc, open);
	});

	let stage = demo(doc, page, "At the pointer");
	let area = element(doc, stage, Tag::Div, "target");
	doc.set_text(area, "Click anywhere in this box");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on(area, EventKind::Click, move |doc, ev| {
		file_menu(out).open(doc, ev.x, ev.y);
	});

	let stage = demo(doc, page, "Menu bar: ← and → move, ↓ opens");
	let bar = element(doc, stage, Tag::Div, "menubar");
	let out = readout(doc, stage, "Nothing chosen yet");
	type MakeMenu = fn(NodeId) -> Menu;
	let menus: [(&str, MakeMenu); 2] = [("File", file_menu), ("View", view_menu)];
	let titles = menus.map(|(label, _)| {
		let title = element(doc, bar, Tag::Button, "menubar-title");
		doc.set_text(title, label);
		MenuBar::title(doc, title, label == "File");
		title
	});
	let open = move |doc: &mut Document, title: NodeId| {
		if let Some(i) = titles.iter().position(|&node| node == title) {
			(menus[i].1)(out).open_below(doc, title);
		}
	};
	MenuBar::attach_with(doc, bar, open);
	for title in titles {
		doc.on(title, EventKind::Click, move |doc, _| open(doc, title));
	}
}
```
