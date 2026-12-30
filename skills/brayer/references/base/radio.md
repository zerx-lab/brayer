# Radio group

> One choice of several that all show

```rust
use brayer::base::{Radio, RadioGroup, RadioGroupChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L98. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn radio(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Arrow keys choose");
	let group = doc.mount_component::<RadioGroup>(
		stage,
		RadioGroup::default()
			.default_value("standard")
			.label("Delivery"),
	);
	doc.add_class(group, "b-radios");
	for (value, text, disabled) in [
		("standard", "Standard, 3 to 5 days", false),
		("express", "Express, tomorrow", false),
		("pickup", "Pickup, not available", true),
	] {
		let radio =
			doc.mount_component::<Radio>(group, Radio::default().value(value).disabled(disabled));
		doc.add_class(radio, "b-radio");
		doc.append_text(radio, text);
	}
	let out = readout(doc, stage, "standard");
	doc.on_action::<RadioGroupChange>(group, move |doc, change| {
		doc.set_text(out, &change.value);
		true
	});
}
```
