# Checkbox

> On, off or mixed

```rust
use brayer::base::{Checkbox, CheckboxChange, Checked};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L51. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a checkbox with the app's check mark and `text`.
fn text_checkbox(doc: &mut Document, parent: NodeId, props: Checkbox, text: &str) -> NodeId {
	let root = doc.mount_component::<Checkbox>(parent, props);
	doc.add_class(root, "b-check");
	let indicator = doc.children(root)[0];
	IconHandle::mount(Icon::Check, doc, indicator);
	doc.append_text(root, text);
	root
}

pub fn checkbox(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keeps its own state");
	let updates =
		text_checkbox(doc, stage, Checkbox::default().default_checked(true), "Product updates");
	let out = readout(doc, stage, "Subscribed");
	doc.on_action::<CheckboxChange>(updates, move |doc, change| {
		doc.set_text(
			out,
			if change.checked {
				"Subscribed"
			} else {
				"Not subscribed"
			},
		);
		true
	});

	let stage = demo(doc, page, "Mixed: stands for the two below");
	let all = text_checkbox(doc, stage, Checkbox::default().checked(Checked::Mixed), "All files");
	let files = [("notes.md", true), ("draft.md", false)]
		.map(|(name, on)| text_checkbox(doc, stage, Checkbox::default().default_checked(on), name));
	for file in files {
		doc.on_action::<CheckboxChange>(file, move |doc, _| {
			let on = files.map(|file| Checkbox::checked_of(doc, file) == Checked::On);
			let checked = match on {
				[true, true] => Checked::On,
				[false, false] => Checked::Off,
				_ => Checked::Mixed,
			};
			doc.patch_component::<Checkbox>(all, Checkbox::default().checked(checked));
			true
		});
	}
	doc.on_action::<CheckboxChange>(all, move |doc, change| {
		doc.patch_component::<Checkbox>(all, Checkbox::default().checked(change.checked));
		for file in files {
			// Given once, it stays the file's own state after the second patch.
			doc.patch_component::<Checkbox>(file, Checkbox::default().checked(change.checked));
			doc.patch_component::<Checkbox>(file, Checkbox::default());
		}
		true
	});

	let stage = demo(doc, page, "Disabled");
	text_checkbox(doc, stage, Checkbox::default().disabled(true), "Not available");
}
```
