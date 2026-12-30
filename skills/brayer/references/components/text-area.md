# Text area

> Several lines, and a message composer

```rust
use brayer::kit::{Composer, ComposerAction, TextArea};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L89. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn text_area(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Text area");
	doc.add_class(stage, "narrow");
	doc.mount_component::<TextArea>(
		stage,
		TextArea::<()>::default().label("Notes").placeholder("Write a few lines").rows(4),
	);
	let stage = demo(doc, page, "Composer: ⏎ sends, ⇧⏎ breaks the line");
	doc.add_class(stage, "narrow");
	let composer = doc.mount_component::<Composer>(
		stage,
		Composer::<()>::default().label("Message").placeholder("Send a message").min_rows(2),
	);
	let out = readout(doc, stage, "Nothing sent yet");
	doc.on_action::<ComposerAction>(composer, move |doc, action| {
		if let ComposerAction::Submit(text) = action {
			doc.set_text(out, &format!("Sent “{text}”"));
			let area = doc
				.component_state::<Composer>(composer)
				.expect("mounted")
				.area();
			area.set_value(doc, "");
		}
		true
	});
}
```
