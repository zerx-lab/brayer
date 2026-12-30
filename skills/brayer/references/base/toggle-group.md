# Toggle group

> Toggles that share one choice or several

```rust
use brayer::base::{Toggle, ToggleGroup, ToggleGroupChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L148. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn toggle_group(doc: &mut Document, page: NodeId) {
	for (title, multiple, on, names) in [
		("One on", false, "Left", ["Left", "Center", "Right"]),
		("Any number on", true, "Bold", ["Bold", "Italic", "Underline"]),
	] {
		let stage = demo(doc, page, title);
		let group = doc.mount_component::<ToggleGroup>(
			stage,
			ToggleGroup::default()
				.multiple(multiple)
				.default_value(vec![on.to_owned()])
				.label(title),
		);
		doc.add_class(group, "b-toggles");
		for name in names {
			let toggle = doc.mount_component::<Toggle>(group, Toggle::default().value(name));
			doc.add_class(toggle, "b-button");
			doc.append_text(toggle, name);
		}
		let out = readout(doc, stage, on);
		doc.on_action::<ToggleGroupChange>(group, move |doc, change| {
			let on = change.value.join(", ");
			doc.set_text(out, if on.is_empty() { "None" } else { &on });
			true
		});
	}
}
```
