# Status

> State dots and a status bar

```rust
use brayer::kit::{DotState, StatusBar, StatusDot, StatusSegment};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/feedback.rs#L141. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn status(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Dots");
	for (label, state) in [("Idle", DotState::Idle), ("Live", DotState::Live), ("Done", DotState::Done)] {
		let line = element(doc, stage, Tag::Div, "dot-line");
		doc.mount_component::<StatusDot>(line, StatusDot::new(state));
		ui!(retain doc, line => <span>{label}</span>);
	}
	let stage = demo(doc, page, "Status bar");
	doc.add_class(stage, "flush");
	let root = doc.mount_component::<StatusBar>(stage, ());
	let bar = *doc.component_state::<StatusBar>(root).expect("just mounted");
	for (parent, segment) in [
		(bar.lead, StatusSegment::action().icon(Icon::Branch).text("main")),
		(bar.lead, StatusSegment::separator()),
		(bar.lead, StatusSegment::fact().text("3 changes")),
		(bar.trail, StatusSegment::fact().text("Ln 12, Col 4")),
		(bar.trail, StatusSegment::action().text("Rust")),
	] {
		doc.mount_component::<StatusSegment>(parent, segment);
	}
}
```
