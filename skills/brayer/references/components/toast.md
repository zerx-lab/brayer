# Toast

> A brief notice

```rust
use brayer::kit::{Button, ToastLevel};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/feedback.rs#L101. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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
```
