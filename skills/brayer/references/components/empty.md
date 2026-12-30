# Empty state

> Nothing here yet, loading, or failed

```rust
use brayer::kit::{Empty, EmptyKind, PlaceholderShape};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/feedback.rs#L121. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn empty(doc: &mut Document, page: NodeId) {
	for (title, kind, icon, text, body) in [
		("Empty", EmptyKind::Empty, Icon::Inbox, "No messages", "New messages show up here."),
		("Error", EmptyKind::Error, Icon::Warn, "Could not load", "Check your connection."),
	] {
		let stage = demo(doc, page, title);
		doc.add_class(stage, "roomy");
		doc.mount_component::<Empty>(stage, Empty::default().kind(kind).icon(icon).title(text).body(body));
	}
	for (title, shape) in [
		("Loading rows", PlaceholderShape::Rows(3)),
		("Loading text", PlaceholderShape::Text(3)),
	] {
		let stage = demo(doc, page, title);
		let root = element(doc, stage, Tag::Div, "skeleton");
		doc.set_attr(root, "aria-label", title);
		Empty::placeholder(doc, root, shape, 7);
	}
}
```
