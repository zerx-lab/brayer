# Resizable

> Panels that share their room

```rust
use brayer::base::{Editor, Resizable, ResizableChange, ResizablePanel};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L916. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn resizable(doc: &mut Document, page: NodeId) {
	for (title, vertical, names) in [
		("Side by side", false, &["Files", "Editor", "Outline"][..]),
		("One above the other", true, &["Editor", "Terminal"][..]),
	] {
		let stage = demo(doc, page, title);
		let panels = (0..names.len())
			.map(|i| ResizablePanel::new(if i == 1 { 2.0 } else { 1.0 }).min(48.0))
			.collect();
		let split = doc.mount_component::<Resizable>(
			stage,
			Resizable::default().panels(panels).vertical(vertical),
		);
		doc.add_class(split, "b-split");
		for (i, name) in names.iter().enumerate() {
			if let Some(panel) = Resizable::panel(doc, split, i) {
				doc.append_text(panel, name);
			}
		}
		let out = readout(doc, stage, "Drag a handle");
		doc.on_action::<ResizableChange>(split, move |doc, change| {
			let total: f32 = change.sizes.iter().sum();
			let parts: Vec<_> = change
				.sizes
				.iter()
				.map(|size| format!("{:.0}%", size / total * 100.0))
				.collect();
			doc.set_text(out, &parts.join(" · "));
			true
		});
	}
}
```
