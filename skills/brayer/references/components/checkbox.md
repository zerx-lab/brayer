# Checkbox

> On, off or mixed

```rust
use brayer::kit::{CheckAction, CheckState, Checkbox};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L147. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn checkbox(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "States");
	for checkbox in [
		Checkbox::<()>::default().label("Off"),
		Checkbox::default().label("On").checked(true),
		Checkbox::default().label("Mixed").state(CheckState::Mixed),
		Checkbox::default().label("Disabled").disabled(true),
	] {
		doc.mount_component::<Checkbox>(stage, checkbox);
	}
	let stage = demo(doc, page, "Change");
	let agree = doc.mount_component::<Checkbox>(stage, Checkbox::<()>::default().label("Send me news"));
	let out = readout(doc, stage, "Off");
	echo(doc, agree, out, |CheckAction::Changed(on)| if *on { "On" } else { "Off" }.to_owned());
}
```
