# Accordion

> Sections that open one at a time or together

```rust
use brayer::base::{Accordion, Collapsible, CollapsiblePanel, CollapsibleTrigger};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L202. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn accordion(doc: &mut Document, page: NodeId) {
	for (title, multiple) in [("One open at a time", false), ("Any number open", true)] {
		let stage = demo(doc, page, title);
		let accordion = doc.mount_component::<Accordion>(
			stage,
			Accordion::default()
				.multiple(multiple)
				.default_value(vec!["ship".to_owned()]),
		);
		doc.add_class(accordion, "b-accordion");
		for (value, question, answer) in [
			("ship", "When does it ship?", "Orders leave the next working day."),
			("return", "Can I return it?", "Within 30 days, unused."),
			("repair", "Who repairs it?", "Any of our workshops."),
		] {
			section(doc, accordion, Collapsible::default().value(value), question, answer);
		}
	}
}
```
