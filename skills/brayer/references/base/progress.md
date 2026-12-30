# Progress

> How far along something is

```rust
use brayer::base::{Button, Progress};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L619. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

pub fn progress(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Moves with its value");
	let bar = doc.mount_component::<Progress>(stage, Progress::default().value(40.0).label("Copy"));
	doc.add_class(bar, "b-progress");
	for (name, value) in [("0%", 0.0), ("40%", 40.0), ("100%", 100.0)] {
		let button = text_button(doc, stage, Button::default(), name);
		doc.on(button, EventKind::Click, move |doc, _| {
			doc.patch_component::<Progress>(bar, Progress::default().value(value).label("Copy"));
		});
	}

	let stage = demo(doc, page, "Not known yet");
	let bar = doc.mount_component::<Progress>(stage, Progress::default().label("Connecting"));
	doc.add_class(bar, "b-progress");
}
```
