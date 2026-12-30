# Nav stack

> Pages over pages, with a way back

```rust
use brayer::base::{Button, NavStack, NavStackChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L994. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

/// Fills a page of the nav stack, which leads one deeper.
fn nav_page(doc: &mut Document, stack: NodeId, page: NodeId, depth: usize) {
	let title = element(doc, page, Tag::Div, "b-title");
	doc.append_text(title, &format!("Page {depth}"));
	let deeper = text_button(doc, page, Button::default(), "Go deeper");
	doc.on(deeper, EventKind::Click, move |doc, _| {
		NavStack::push(doc, stack, |doc, page| nav_page(doc, stack, page, depth + 1));
	});
}

pub fn nav_stack(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Each page keeps its state and focus");
	let stack = doc.mount_component::<NavStack>(stage, NavStack::default().label("Pages"));
	doc.add_class(stack, "b-nav");
	NavStack::push(doc, stack, |doc, page| nav_page(doc, stack, page, 1));
	let out = readout(doc, stage, "1 page, 0 ahead");
	let back = text_button(doc, stage, Button::default().disabled(true), "Back");
	let forward = text_button(doc, stage, Button::default().disabled(true), "Forward");
	doc.on(back, EventKind::Click, move |doc, _| {
		NavStack::pop(doc, stack);
	});
	doc.on(forward, EventKind::Click, move |doc, _| {
		NavStack::forward(doc, stack);
	});
	doc.on_action::<NavStackChange>(stack, move |doc, change| {
		doc.set_text(out, &format!("Page {}, {} ahead", change.depth, change.ahead));
		doc.patch_component::<Button>(back, Button::default().disabled(change.depth < 2));
		doc.patch_component::<Button>(forward, Button::default().disabled(change.ahead == 0));
		true
	});
}
```
