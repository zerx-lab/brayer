# Switch

> Turns a setting on or off

```rust
use brayer::base::{Switch, SwitchChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L280. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn switch(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keeps its own state");
	let wifi =
		doc.mount_component::<Switch>(stage, Switch::default().default_checked(true).label("Wi-Fi"));
	let out = readout(doc, stage, "Wi-Fi is on");
	doc.on_action::<SwitchChange>(wifi, move |doc, change| {
		doc.set_text(
			out,
			if change.checked {
				"Wi-Fi is on"
			} else {
				"Wi-Fi is off"
			},
		);
		true
	});

	let stage = demo(doc, page, "Controlled: the app refuses to turn it off");
	let locked = doc
		.mount_component::<Switch>(stage, Switch::default().checked(true).label("Required setting"));
	let out = readout(doc, stage, "On");
	doc.on_action::<SwitchChange>(locked, move |doc, _| {
		doc.set_text(out, "An administrator keeps this on");
		true
	});

	let stage = demo(doc, page, "Disabled");
	let off = doc.mount_component::<Switch>(
		stage,
		Switch::default()
			.disabled(true)
			.label("Unavailable setting"),
	);
	for node in [wifi, locked, off] {
		doc.add_class(node, "b-switch");
	}
}
```
