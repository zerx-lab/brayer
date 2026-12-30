# Tooltip

> A few words about a control

```rust
use brayer::base::{Button, Tooltip};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L595. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

pub fn tooltip(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Waits once, then follows the pointer along");
	for (name, about) in [
		("Cut", "Moves the selection to the clipboard"),
		("Copy", "Copies the selection"),
		("Paste", "Inserts what was copied last"),
	] {
		let trigger = text_button(doc, stage, Button::default(), name);
		let tip = doc.mount_component::<Tooltip>(stage, Tooltip::default().trigger(trigger));
		doc.add_class(tip, "b-tip");
		doc.append_text(tip, about);
	}
}
```
