# Keyboard

> Shortcuts as keycaps

```rust
use brayer::kit::{Kbd, Kbds};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/actions.rs#L148. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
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
```
