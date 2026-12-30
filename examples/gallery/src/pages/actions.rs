//! Buttons, menus, toolbars and shortcuts.

use std::cell::Cell;

use brayer::{
	icons::Icon,
	kit::{Button, IconButton, Kbd, Kbds, Menu, MenuBar, MenuItem, Toolbar},
	ui::{Document, EventKind, NodeId, Tag},
};

use super::{demo, element, readout};

pub fn button(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Kinds");
	for button in [
		Button::default().label("Primary").accent(true),
		Button::default().label("Default"),
		Button::default().label("Quiet").quiet(true),
		Button::default().label("Delete").danger(true),
	] {
		doc.mount_component::<Button>(stage, button);
	}

	let stage = demo(doc, page, "Icons and sizes");
	doc.mount_component::<Button>(
		stage,
		Button::default().label("Download").icon(Some(Icon::Download)),
	);
	doc.mount_component::<Button>(
		stage,
		Button::default().label("Small").icon(Some(Icon::Plus)).sm(true),
	);
	for (icon, label) in [(Icon::Star, "Star"), (Icon::Share, "Share"), (Icon::Trash, "Delete")] {
		doc.mount_component::<IconButton>(
			stage,
			IconButton::default().icon(icon).label(label).title(label),
		);
	}

	let stage = demo(doc, page, "States");
	doc.mount_component::<Button>(stage, Button::default().label("Disabled").disabled(true));
	doc.mount_component::<Button>(stage, Button::default().label("Saving").busy(true));
	let toggle = doc.mount_component::<Button>(stage, Button::default().label("Bold").on(true));
	let on = Cell::new(true);
	doc.on(toggle, EventKind::Click, move |doc, _| {
		on.set(!on.get());
		doc.patch_component::<Button>(toggle, Button::default().label("Bold").on(on.get()));
	});

	let stage = demo(doc, page, "Click");
	let add = doc.mount_component::<Button>(stage, Button::default().label("Add one").accent(true));
	let out = readout(doc, stage, "0 clicks");
	let clicks = Cell::new(0);
	doc.on(add, EventKind::Click, move |doc, _| {
		clicks.set(clicks.get() + 1);
		doc.set_text(out, &format!("{} clicks", clicks.get()));
	});
}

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

pub fn toolbar(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Lead, title and actions");
	let root = doc.mount_component::<Toolbar>(stage, Toolbar::default().label("Document"));
	let bar = *doc.component_state::<Toolbar>(root).expect("just mounted");
	for (parent, icon, label) in [
		(bar.lead, Icon::ArrowLeft, "Back"),
		(bar.actions, Icon::Undo, "Undo"),
		(bar.actions, Icon::Redo, "Redo"),
		(bar.actions, Icon::Share, "Share"),
	] {
		doc.mount_component::<IconButton>(
			parent,
			IconButton::default().icon(icon).label(label).title(label),
		);
	}
	doc.append_text(bar.title, "Quarterly report");
	bar.refresh(doc);
}

pub fn kbd(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keys");
	for key in ["⌘", "⇧", "⌥", "⏎", "Esc", "Tab", "F5"] {
		doc.mount_component::<Kbd>(stage, Kbd::default().key(key));
	}
	let stage = demo(doc, page, "Shortcuts");
	for keys in [&["⌘", "K"][..], &["⌘", "⇧", "P"], &["⌥", "↑"]] {
		doc.mount_component::<Kbds>(stage, Kbds::default().keys(keys));
	}
	let stage = demo(doc, page, "Press any key");
	let field = element(doc, stage, Tag::Div, "target");
	doc.set_attr(field, "tabindex", "0");
	doc.set_text(field, "Click here, then type");
	doc.on(field, EventKind::KeyDown, move |doc, ev| {
		if let Some(key) = &ev.key {
			let text = format!("{key:?}");
			doc.set_text(field, &text);
		}
	});
}
