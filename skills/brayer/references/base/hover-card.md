# Hover card

> A preview of where something leads

```rust
use brayer::base::{HoverCard, Link};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L609. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn hover_card(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "The pointer can move onto it");
	let link = doc.mount_component::<Link>(stage, Link::default().href("app:brayer"));
	doc.add_class(link, "b-link");
	doc.append_text(link, "@brayer");
	let card = doc.mount_component::<HoverCard>(stage, HoverCard::default().trigger(link));
	doc.add_class(card, "b-surface");
	doc.append_text(card, "Native interfaces in Rust, written with DOM and CSS.");
}
```
