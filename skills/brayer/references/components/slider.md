# Slider

> A value along a track

```rust
use brayer::kit::{ContinuousSlider, ContinuousSliderAction, Slider, SliderAction};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L254. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Shows what `node`'s actions say, as `text` words them.
fn echo<A: 'static>(
	doc: &mut Document,
	node: NodeId,
	out: NodeId,
	text: impl Fn(&A) -> String + 'static,
) {
	doc.on_action::<A>(node, move |doc, action| {
		doc.set_text(out, &text(action));
		true
	});
}

pub fn slider(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Steps");
	let sizes = ["1", "2", "4", "8", "16"];
	let cores = doc.mount_component::<Slider>(
		stage,
		Slider::<()>::new("Cores", strings(sizes)).value(2),
	);
	let out = readout(doc, stage, "4 cores");
	echo(doc, cores, out, move |action| {
		let (SliderAction::Input(i) | SliderAction::Commit(i)) = action;
		format!("{} cores", sizes[*i])
	});

	let stage = demo(doc, page, "Continuous");
	let volume = doc.mount_component::<ContinuousSlider>(
		stage,
		Slider::<()>::continuous("Volume", 0.0, 100.0, 40.0),
	);
	let out = readout(doc, stage, "40%");
	echo(doc, volume, out, |action| {
		let (ContinuousSliderAction::Input(value) | ContinuousSliderAction::Commit(value)) = action;
		format!("{value:.0}%")
	});
}
```
