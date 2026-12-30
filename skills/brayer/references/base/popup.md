# Popup

> A bare surface beside any element

```rust
use brayer::base::{Button, Input, Popup, PopupDismiss};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L544. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

pub fn popup(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "The app opens and closes it");
	let button = text_button(doc, stage, Button::default(), "Details");
	let details = move |open| Popup::default().anchor(button).gap(6.0).open(open);
	let popup = doc.mount_component::<Popup>(stage, details(false));
	doc.add_class(popup, "b-surface");
	doc.append_text(popup, "Focus stays on the button");
	let out = readout(doc, stage, "Closed");
	doc.on(button, EventKind::Click, move |doc, _| {
		let open = !Popup::is_open(doc, popup);
		doc.patch_component::<Popup>(popup, details(open));
		doc.set_text(out, if open { "Open" } else { "Closed by the button" });
	});
	doc.on_action::<PopupDismiss>(popup, move |doc, asked| {
		doc.patch_component::<Popup>(popup, details(false));
		doc.set_text(
			out,
			if asked.outside {
				"Closed by a press outside"
			} else {
				"Closed by Escape"
			},
		);
		true
	});

	let stage = demo(doc, page, "Beside a field while it has focus");
	let props = Input::default().label("Password").placeholder("Password");
	let field = doc.mount_component::<Input>(stage, props);
	doc.add_class(field, "b-field");
	let hint = move |open| {
		Popup::default()
			.anchor(field)
			.side(Side::Right)
			.gap(6.0)
			.open(open)
	};
	let popup = doc.mount_component::<Popup>(stage, hint(false));
	doc.add_class(popup, "b-surface");
	doc.append_text(popup, "At least 12 characters");
	for (event, open) in [(EventKind::Focus, true), (EventKind::Blur, false)] {
		doc.on(field, event, move |doc, _| {
			doc.patch_component::<Popup>(popup, hint(open));
		});
	}
	doc.on_action::<PopupDismiss>(popup, move |doc, _| {
		doc.patch_component::<Popup>(popup, hint(false));
		true
	});
}
```
