# Split

> Panes with a draggable divider

```rust
use brayer::kit::{Axis, Split};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/navigation.rs#L142. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn split(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Drag a divider; double-click resets it");
	doc.add_classes(stage, "tall flush");
	let outer = doc.mount_component::<Split>(
		stage,
		Split::<()>::default().fraction(0.32).min(90.0, 160.0).label("Resize sidebar"),
	);
	let outer = Split::handle(doc, outer).expect("just mounted");
	let inner = doc.mount_component::<Split>(
		outer.second,
		Split::<()>::default()
			.axis(Axis::Column)
			.fraction(0.64)
			.min(60.0, 60.0)
			.label("Resize output"),
	);
	let inner = Split::handle(doc, inner).expect("just mounted");
	for (parent, label) in [(outer.first, "Sidebar"), (inner.first, "Editor"), (inner.second, "Output")] {
		let pane = element(doc, parent, Tag::Div, "pane");
		ui!(retain doc, pane => <span class="dim">{label}</span>);
	}
}
```
