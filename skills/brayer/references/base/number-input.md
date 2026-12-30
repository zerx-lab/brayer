# Number input

> A number typed or stepped

```rust
use brayer::base::{NumberInput, NumberInputChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L461. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn number_input(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "From 1 to 20");
	let guests = doc.mount_component::<NumberInput>(
		stage,
		NumberInput::default()
			.label("Guests")
			.default_value(2.0)
			.min(1.0)
			.max(20.0),
	);
	doc.add_class(guests, "b-number");
	let parts = doc.children(guests).to_vec();
	doc.append_text(parts[0], "−");
	doc.append_text(parts[2], "+");
	let out = readout(doc, stage, "2 guests");
	doc.on_action::<NumberInputChange>(guests, move |doc, change| {
		doc.set_text(out, &format!("{} guests", change.value));
		true
	});
}
```
