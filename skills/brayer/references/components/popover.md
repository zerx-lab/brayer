# Popover

> Content anchored to a control

```rust
use brayer::kit::{Button, Popover, PopoverAnchor, PopoverDismiss, PopoverFocus, Switch};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/feedback.rs#L78. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Appends a button that runs `f`.
fn trigger(
	doc: &mut Document,
	parent: NodeId,
	label: &str,
	f: impl Fn(&mut Document, NodeId) + 'static,
) {
	let button = doc.mount_component::<Button>(parent, Button::default().label(label));
	doc.on(button, EventKind::Click, move |doc, _| f(doc, button));
}

pub fn popover(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Under its button");
	trigger(doc, stage, "View options", |doc, button| {
		Popover::new()
			.anchor(PopoverAnchor::Node(button))
			.dismiss(PopoverDismiss::Light { invoker: Some(button) })
			.focus(PopoverFocus::MoveIn)
			.role("dialog", "View options")
			.content(|doc, root| {
				let list = element(doc, root, Tag::Div, "pop-list");
				for (label, on) in [("Show grid", true), ("Snap to grid", false), ("Rulers", false)] {
					doc.mount_component::<Switch>(list, Switch::<()>::default().label(label).checked(on));
				}
			})
			.open_window(doc);
	});

	let stage = demo(doc, page, "Tooltip: rest the pointer on a button");
	for (label, title) in [("Save", "Save (⌘S)"), ("Run", "Build and run the app")] {
		doc.mount_component::<Button>(stage, Button::default().label(label).title(title));
	}
}
```
