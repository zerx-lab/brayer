# Slider

> A number picked by dragging

```rust
use brayer::base::{Slider, SliderChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L500. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn slider(doc: &mut Document, page: NodeId) {
	for (title, max, step, value) in [("By one", 100.0, 1.0, 40.0), ("By a quarter", 2.0, 0.25, 1.0)]
	{
		let stage = demo(doc, page, title);
		let slider = doc.mount_component::<Slider>(
			stage,
			Slider::default()
				.label(title)
				.max(max)
				.step(step)
				.default_value(value),
		);
		doc.add_class(slider, "b-slider");
		let out = readout(doc, stage, &value.to_string());
		doc.on_action::<SliderChange>(slider, move |doc, change| {
			doc.set_text(out, &change.value.to_string());
			true
		});
	}
}
```
