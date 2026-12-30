//! Telling the user something, and asking them.

use std::{cell::Cell, rc::Rc};

use brayer::{
	icons::Icon,
	kit::{
		Button, Dialog, DialogHandle, DialogSize, DotState, Empty, EmptyKind, PlaceholderShape,
		Popover, PopoverAnchor, PopoverDismiss, PopoverFocus, StatusBar, StatusDot, StatusSegment,
		Switch, TextField, ToastLevel, form, toast_action, toast_level,
	},
	ui::{Document, EventKind, NodeId, Tag, ui},
};

use super::{demo, element, readout};

/// Appends a button that runs `f`.
fn trigger(
	doc: &mut Document,
	parent: NodeId,
	label: &str,
	f: impl Fn(&mut Document, NodeId) + 'static,
) {
	let button = doc.mount_component::<Button>(parent, Button::default().label(label));
	doc.on(button, EventKind::Click, move |doc, _| f(doc, button));
}

/// Opens `dialog` over the app; its primary button closes it, saying `done`
/// in `out`.
fn ask(doc: &mut Document, dialog: Dialog, verb: &str, out: NodeId, done: &'static str) {
	let app = doc.get_element_by_id("app").expect("the shell is mounted");
	let slot: Rc<Cell<Option<DialogHandle>>> = Rc::default();
	let own = Rc::clone(&slot);
	let handle = dialog
		.primary(verb, move |doc| {
			doc.set_text(out, done);
			if let Some(dialog) = own.get() {
				dialog.close(doc);
			}
		})
		.open(doc, app);
	slot.set(Some(handle));
}

pub fn dialog(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Form");
	let out = element(doc, stage, Tag::P, "readout");
	trigger(doc, stage, "Edit profile", move |doc, _| {
		let dialog = Dialog::new("Edit profile")
			.subtitle("Shown to your team")
			.icon(Icon::User)
			.size(DialogSize::Md)
			.body(|doc, body| {
				let rows = form::section(doc, body, None);
				for (label, value) in [("Name", "Ada Lovelace"), ("Role", "Engineer")] {
					let row = form::row(doc, rows, label);
					doc.mount_component::<TextField>(
						row.control,
						TextField::<()>::default().label(label).value(value),
					);
				}
			});
		ask(doc, dialog, "Save", out, "Saved");
	});

	let stage = demo(doc, page, "Confirmation");
	let out = element(doc, stage, Tag::P, "readout");
	trigger(doc, stage, "Delete project…", move |doc, _| {
		let dialog = Dialog::new("Delete “gallery”?")
			.subtitle("Its files go to the trash.")
			.alert()
			.danger(true)
			.size(DialogSize::Sm);
		ask(doc, dialog, "Delete", out, "Deleted");
	});
}

pub fn popover(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Under its button");
	trigger(doc, stage, "View options", |doc, button| {
		Popover::new()
			.anchor(PopoverAnchor::Node(button))
			.dismiss(PopoverDismiss::Light { invoker: Some(button) })
			.focus(PopoverFocus::MoveIn)
			.role("dialog", "View options")
			.content(|doc, root| {
				let list = element(doc, root, Tag::Div, "pop-list");
				for (label, on) in [("Show grid", true), ("Snap to grid", false), ("Rulers", false)] {
					doc.mount_component::<Switch>(list, Switch::<()>::default().label(label).checked(on));
				}
			})
			.open_window(doc);
	});

	let stage = demo(doc, page, "Tooltip: rest the pointer on a button");
	for (label, title) in [("Save", "Save (⌘S)"), ("Run", "Build and run the app")] {
		doc.mount_component::<Button>(stage, Button::default().label(label).title(title));
	}
}

pub fn toast(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Levels");
	for (label, level, text, sub) in [
		("Success", ToastLevel::Success, "Saved", "gallery.css"),
		("Info", ToastLevel::Info, "Update available", "Version 0.2.0"),
		("Warning", ToastLevel::Warning, "Low disk space", "1.2 GB left"),
		("Error", ToastLevel::Error, "Could not connect", "The server did not answer"),
	] {
		trigger(doc, stage, label, move |doc, _| toast_level(doc, level, text, sub));
	}
	let stage = demo(doc, page, "With an action");
	let out = readout(doc, stage, "1 message");
	trigger(doc, stage, "Archive message", move |doc, _| {
		doc.set_text(out, "No messages");
		toast_action(doc, ToastLevel::Info, "Message archived", "", "Undo", "⌘Z", move |doc| {
			doc.set_text(out, "1 message");
		});
	});
}

pub fn empty(doc: &mut Document, page: NodeId) {
	for (title, kind, icon, text, body) in [
		("Empty", EmptyKind::Empty, Icon::Inbox, "No messages", "New messages show up here."),
		("Error", EmptyKind::Error, Icon::Warn, "Could not load", "Check your connection."),
	] {
		let stage = demo(doc, page, title);
		doc.add_class(stage, "roomy");
		doc.mount_component::<Empty>(stage, Empty::default().kind(kind).icon(icon).title(text).body(body));
	}
	for (title, shape) in [
		("Loading rows", PlaceholderShape::Rows(3)),
		("Loading text", PlaceholderShape::Text(3)),
	] {
		let stage = demo(doc, page, title);
		let root = element(doc, stage, Tag::Div, "skeleton");
		doc.set_attr(root, "aria-label", title);
		Empty::placeholder(doc, root, shape, 7);
	}
}

pub fn status(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Dots");
	for (label, state) in [("Idle", DotState::Idle), ("Live", DotState::Live), ("Done", DotState::Done)] {
		let line = element(doc, stage, Tag::Div, "dot-line");
		doc.mount_component::<StatusDot>(line, StatusDot::new(state));
		ui!(retain doc, line => <span>{label}</span>);
	}
	let stage = demo(doc, page, "Status bar");
	doc.add_class(stage, "flush");
	let root = doc.mount_component::<StatusBar>(stage, ());
	let bar = *doc.component_state::<StatusBar>(root).expect("just mounted");
	for (parent, segment) in [
		(bar.lead, StatusSegment::action().icon(Icon::Branch).text("main")),
		(bar.lead, StatusSegment::separator()),
		(bar.lead, StatusSegment::fact().text("3 changes")),
		(bar.trail, StatusSegment::fact().text("Ln 12, Col 4")),
		(bar.trail, StatusSegment::action().text("Rust")),
	] {
		doc.mount_component::<StatusSegment>(parent, segment);
	}
}
