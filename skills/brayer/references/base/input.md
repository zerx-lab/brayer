# Input

> Text on one line

```rust
use brayer::base::{Input, InputChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L364. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn input(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "One line");
	let props = Input::default().label("Name").placeholder("Name");
	let name = doc.mount_component::<Input>(stage, props);
	doc.add_class(name, "b-field");
	let out = readout(doc, stage, "Type, then press Enter");
	doc.on_action::<InputChange>(name, move |doc, change| {
		let verb = if change.submit { "Sent" } else { "Typing" };
		doc.set_text(out, &format!("{verb}: {}", change.value));
		true
	});

	let stage = demo(doc, page, "Marked as wrong");
	let props = Input::default()
		.label("Email")
		.default_value("not an address");
	let email = doc.mount_component::<Input>(stage, props.invalid(true));
	doc.add_class(email, "b-field");
}
```
