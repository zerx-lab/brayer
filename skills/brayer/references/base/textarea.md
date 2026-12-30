# Textarea

> Text on several lines

```rust
use brayer::base::{Input, InputChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L384. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn textarea(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Enter starts a new line");
	let props = Input::default()
		.label("Note")
		.placeholder("Note")
		.multiline(true);
	let note = doc.mount_component::<Input>(stage, props);
	doc.add_class(note, "b-field");
	let out = readout(doc, stage, "0 characters");
	doc.on_action::<InputChange>(note, move |doc, change| {
		doc.set_text(out, &format!("{} characters", change.value.chars().count()));
		true
	});

	let stage = demo(doc, page, "Disabled");
	let props = Input::default()
		.label("Archived note")
		.default_value("Archived notes\ncannot be edited.")
		.multiline(true);
	let archived = doc.mount_component::<Input>(stage, props.disabled(true));
	doc.add_class(archived, "b-field");
}
```
