# Popover

> Content anchored to its trigger

```rust
use brayer::base::{Align, Button, Popover, PopoverChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L521. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

fn stage_sides(doc: &mut Document, stage: NodeId) {
	for (side, name) in
		[(Side::Above, "Above"), (Side::Below, "Below"), (Side::Left, "Left"), (Side::Right, "Right")]
	{
		let trigger = text_button(doc, stage, Button::default(), name);
		let props = Popover::default()
			.trigger(trigger)
			.side(side)
			.align(Align::Center);
		let surface = doc.mount_component::<Popover>(stage, props.gap(6.0).label(name));
		doc.add_class(surface, "b-surface");
		doc.append_text(surface, "Flips when there is no room");
	}
}

pub fn popover(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Focus moves in, and back on Escape");
	let trigger = text_button(doc, stage, Button::default(), "Rename");
	let surface = doc.mount_component::<Popover>(
		stage,
		Popover::default().trigger(trigger).gap(6.0).label("Rename"),
	);
	doc.add_class(surface, "b-surface");
	let field = element(doc, surface, Tag::Input, "b-field");
	doc.set_attr(field, "aria-label", "Name");
	doc.set_attr(field, "placeholder", "Name");
	let done = text_button(doc, surface, Button::default(), "Done");
	doc.on(done, EventKind::Click, move |doc, _| Popover::set_open(doc, surface, false));
	let out = readout(doc, stage, "Closed");
	doc.on_action::<PopoverChange>(surface, move |doc, change| {
		doc.set_text(out, if change.open { "Open" } else { "Closed" });
		true
	});

	let stage = demo(doc, page, "Sides, centered on the trigger");
	stage_sides(doc, stage);
}
```
