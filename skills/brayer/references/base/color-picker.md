# Color picker

> A color by area, hue or code

```rust
use brayer::base::{Color, ColorPicker, ColorPickerChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L864. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn color_picker(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Area, hue, code and swatches");
	let blue = Color { r: 0x33, g: 0x66, b: 0xff };
	let swatches = [0xe5_484d, 0xf7_6b15, 0x30_a46c, 0x33_66ff, 0x8e_4ec6, 0x1c_2024]
		.map(|rgb: u32| Color { r: (rgb >> 16) as u8, g: (rgb >> 8) as u8, b: rgb as u8 })
		.to_vec();
	let picker = doc.mount_component::<ColorPicker>(
		stage,
		ColorPicker::default()
			.label("Accent")
			.default_value(blue)
			.swatches(swatches),
	);
	doc.add_class(picker, "b-color");
	let popup = doc.children(picker)[1];
	doc.add_class(popup, "b-surface");
	let out = readout(doc, stage, &blue.to_string());
	doc.on_action::<ColorPickerChange>(picker, move |doc, change| {
		doc.set_text(out, &change.value.to_string());
		true
	});
}
```
