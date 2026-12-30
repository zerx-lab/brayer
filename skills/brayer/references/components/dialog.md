# Dialog

> Asks before going on

```rust
use brayer::kit::{Button, Dialog, DialogHandle, DialogSize, TextField};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/feedback.rs#L45. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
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
```
