# Toast

> Messages that leave by themselves

```rust
use brayer::base::{Button, Toast, ToastAction, Toasts};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L760. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

pub fn toast(doc: &mut Document, page: NodeId) {
	let toasts = doc.mount_component::<Toasts>(page, Toasts::default());
	doc.add_class(toasts, "b-toasts");

	let stage = demo(doc, page, "Leaves by itself, not under the pointer");
	let save = text_button(doc, stage, Button::default(), "Save");
	doc.on(save, EventKind::Click, move |doc, _| {
		let toast = Toast::default()
			.title("Saved")
			.text("Your changes are up to date.");
		Toasts::push(doc, toasts, toast);
	});

	let stage = demo(doc, page, "With an action");
	let delete = text_button(doc, stage, Button::default(), "Delete");
	let out = readout(doc, stage, "notes.md is here");
	doc.on(delete, EventKind::Click, move |doc, _| {
		doc.set_text(out, "notes.md is deleted");
		let toast = Toast::default().title("Deleted notes.md").action("Undo");
		Toasts::push(doc, toasts, toast);
	});
	doc.on_action::<ToastAction>(toasts, move |doc, _| {
		doc.set_text(out, "notes.md is here");
		true
	});

	let stage = demo(doc, page, "Stays until closed, read out at once");
	let fail = text_button(doc, stage, Button::default(), "Fail");
	doc.on(fail, EventKind::Click, move |doc, _| {
		let toast = Toast::default()
			.title("Could not save")
			.text("The disk is full.");
		Toasts::push(doc, toasts, toast.urgent(true).timeout(0.0));
	});
}
```
