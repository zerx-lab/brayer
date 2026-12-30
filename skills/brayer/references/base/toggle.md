# Toggle

> A button that stays pressed

```rust
use brayer::base::{Toggle, ToggleChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L124. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn toggle(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Alone");
	let mute = doc.mount_component::<Toggle>(stage, Toggle::default());
	doc.add_class(mute, "b-button");
	doc.append_text(mute, "Mute");
	let out = readout(doc, stage, "Sound is on");
	doc.on_action::<ToggleChange>(mute, move |doc, change| {
		doc.set_text(
			out,
			if change.pressed {
				"Sound is off"
			} else {
				"Sound is on"
			},
		);
		true
	});

	let stage = demo(doc, page, "Disabled");
	let off = doc.mount_component::<Toggle>(stage, Toggle::default().disabled(true));
	doc.add_class(off, "b-button");
	doc.append_text(off, "Mute");
}
```
