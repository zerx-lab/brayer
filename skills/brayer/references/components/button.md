# Button

> Runs an action

```rust
use brayer::kit::{Button, IconButton};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/actions.rs#L13. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn button(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Kinds");
	for button in [
		Button::default().label("Primary").accent(true),
		Button::default().label("Default"),
		Button::default().label("Quiet").quiet(true),
		Button::default().label("Delete").danger(true),
	] {
		doc.mount_component::<Button>(stage, button);
	}

	let stage = demo(doc, page, "Icons and sizes");
	doc.mount_component::<Button>(
		stage,
		Button::default().label("Download").icon(Some(Icon::Download)),
	);
	doc.mount_component::<Button>(
		stage,
		Button::default().label("Small").icon(Some(Icon::Plus)).sm(true),
	);
	for (icon, label) in [(Icon::Star, "Star"), (Icon::Share, "Share"), (Icon::Trash, "Delete")] {
		doc.mount_component::<IconButton>(
			stage,
			IconButton::default().icon(icon).label(label).title(label),
		);
	}

	let stage = demo(doc, page, "States");
	doc.mount_component::<Button>(stage, Button::default().label("Disabled").disabled(true));
	doc.mount_component::<Button>(stage, Button::default().label("Saving").busy(true));
	let toggle = doc.mount_component::<Button>(stage, Button::default().label("Bold").on(true));
	let on = Cell::new(true);
	doc.on(toggle, EventKind::Click, move |doc, _| {
		on.set(!on.get());
		doc.patch_component::<Button>(toggle, Button::default().label("Bold").on(on.get()));
	});

	let stage = demo(doc, page, "Click");
	let add = doc.mount_component::<Button>(stage, Button::default().label("Add one").accent(true));
	let out = readout(doc, stage, "0 clicks");
	let clicks = Cell::new(0);
	doc.on(add, EventKind::Click, move |doc, _| {
		clicks.set(clicks.get() + 1);
		doc.set_text(out, &format!("{} clicks", clicks.get()));
	});
}
```
