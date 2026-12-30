# Collapsible

> Content that opens under its heading

```rust
use brayer::base::{Collapsible, CollapsiblePanel, CollapsibleTrigger};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L188. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a collapsible with the app's arrow, a heading and a line of text.
fn section(doc: &mut Document, parent: NodeId, props: Collapsible, title: &str, text: &str) {
	let root = doc.mount_component::<Collapsible>(parent, props);
	doc.add_class(root, "b-section");
	let trigger = doc.mount_component::<CollapsibleTrigger>(root, CollapsibleTrigger::default());
	doc.append_text(trigger, title);
	let arrow = IconHandle::mount(Icon::Chev, doc, trigger).root;
	doc.set_attr(arrow, "aria-hidden", "true");
	let panel = doc.mount_component::<CollapsiblePanel>(root, CollapsiblePanel::default());
	doc.append_text(panel, text);
}

pub fn collapsible(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keeps its own state");
	section(
		doc,
		stage,
		Collapsible::default().default_open(true),
		"Release notes",
		"The panel stays mounted while closed and keeps what it holds.",
	);

	let stage = demo(doc, page, "Disabled");
	section(doc, stage, Collapsible::default().disabled(true), "Archived", "Nothing to see.");
}
```
