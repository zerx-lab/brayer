# Button

> Runs an action

```rust
use brayer::base::Button;
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L31. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

pub fn button(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "No look of its own");
	let bare = doc.mount_component::<Button>(stage, Button::default());
	doc.append_text(bare, "Plain text until the app styles it");

	let stage = demo(doc, page, "Styled by the app");
	text_button(doc, stage, Button::default(), "Button");
	text_button(doc, stage, Button::default().disabled(true), "Disabled");
}
```
