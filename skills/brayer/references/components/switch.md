# Switch

> Turns a setting on or off

```rust
use brayer::kit::{Switch, SwitchAction, SwitchLayout};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L163. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn switch(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Compact");
	let wifi =
		doc.mount_component::<Switch>(stage, Switch::<()>::default().label("Wi-Fi").checked(true));
	let out = readout(doc, stage, "On");
	echo(doc, wifi, out, |SwitchAction::Changed(on)| if *on { "On" } else { "Off" }.to_owned());
	doc.mount_component::<Switch>(stage, Switch::<()>::default().label("Disabled").disabled(true));

	let stage = demo(doc, page, "Rows with hints");
	doc.add_class(stage, "narrow");
	for (label, hint, on) in [
		("Notifications", "Tell me when a job ends", true),
		("Sounds", "Play a sound with each notice", false),
	] {
		doc.mount_component::<Switch>(
			stage,
			Switch::<()>::default().layout(SwitchLayout::Row).label(label).hint(hint).checked(on),
		);
	}
}
```
