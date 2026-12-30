# Toolbar

> A title with its actions

```rust
use brayer::kit::{IconButton, Toolbar};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/actions.rs#L129. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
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
```
