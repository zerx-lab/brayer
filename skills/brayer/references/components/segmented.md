# Segmented

> One of a few choices

```rust
use brayer::kit::{Segmented, SegmentedAction};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L184. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn segmented(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Text");
	let range = doc.mount_component::<Segmented>(
		stage,
		Segmented::default().class("mode-seg").options(pairs(["Day", "Week", "Month", "Year"])).value("Week"),
	);
	let out = readout(doc, stage, "Week");
	echo(doc, range, out, |SegmentedAction::Select(value)| value.clone());

	let stage = demo(doc, page, "Icons");
	doc.mount_component::<Segmented>(
		stage,
		Segmented::default()
			.class("mode-seg")
			.icon_option("left", Icon::AlignLeft, "Left")
			.icon_option("center", Icon::AlignCenter, "Center")
			.icon_option("right", Icon::AlignRight, "Right")
			.value("left"),
	);

	let stage = demo(doc, page, "Vertical, with a disabled option");
	doc.mount_component::<Segmented>(
		stage,
		Segmented::default()
			.class("mode-seg vertical")
			.option("free", "Free")
			.option("team", "Team")
			.disabled_option("enterprise", "Enterprise")
			.value("team")
			.vertical(true),
	);
}
```
