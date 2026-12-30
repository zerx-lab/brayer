# Number field

> A number in a range

```rust
use brayer::kit::{FloatRange, NumberAction, NumberField, NumberRange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L123. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Shows what `node`'s actions say, as `text` words them.
fn echo<A: 'static>(
	doc: &mut Document,
	node: NodeId,
	out: NodeId,
	text: impl Fn(&A) -> String + 'static,
) {
	doc.on_action::<A>(node, move |doc, action| {
		doc.set_text(out, &text(action));
		true
	});
}

fn number_text(action: &NumberAction) -> String {
	match action {
		NumberAction::Int(n) => n.to_string(),
		NumberAction::Float(n) => format!("{n:.2}"),
	}
}

pub fn number_field(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Whole numbers: 512 to 65,536 in steps of 512");
	let pages = doc.mount_component::<NumberField>(
		stage,
		NumberField::<()>::default()
			.label("Page size")
			.number(4_096)
			.unit("bytes")
			.stepper(true)
			.range(NumberRange { min: 512, max: 65_536, step: 512 }),
	);
	let out = readout(doc, stage, "4096");
	echo(doc, pages, out, number_text);

	let stage = demo(doc, page, "Decimals");
	let range = FloatRange { min: 0.0, max: 1.0, step: 0.05, precision: 2 };
	let opacity = doc.mount_component::<NumberField<(), brayer::kit::FloatNumber>>(
		stage,
		NumberField::<()>::float(0.8, range).label("Opacity").stepper(true),
	);
	let out = readout(doc, stage, "0.80");
	echo(doc, opacity, out, number_text);
}
```
