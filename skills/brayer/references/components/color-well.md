# Color well

> Picks a color

```rust
use brayer::kit::{ColorWell, ColorWellAction};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L279. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn color_well(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Color");
	let well = doc.mount_component::<ColorWell>(
		stage,
		ColorWell::<()>::default()
			.label("Accent")
			.value(Some("#3d6fff".to_owned()))
			.none("Default")
			.recent(strings(["#e5484d", "#2fae74", "#6e56cf"])),
	);
	let out = readout(doc, stage, "#3d6fff");
	echo(doc, well, out, |ColorWellAction::Change(value)| {
		value.clone().unwrap_or_else(|| "Default".to_owned())
	});
}
```
