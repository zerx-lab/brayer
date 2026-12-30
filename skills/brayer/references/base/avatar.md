# Avatar

> A picture, or initials without one

```rust
use brayer::base::Avatar;
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L703. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn avatar(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Initials until there is a picture");
	for props in [
		Avatar::default().name("Grace Hopper"),
		Avatar::default().name("Ada Lovelace"),
		Avatar::default().name("Three more people").fallback("+3"),
	] {
		let avatar = doc.mount_component::<Avatar>(stage, props);
		doc.add_class(avatar, "b-avatar");
	}
}
```
