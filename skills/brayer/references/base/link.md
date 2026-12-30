# Link

> Leads where the app decides

```rust
use brayer::base::{Link, LinkOpen};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L262. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn link(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "The app decides what opens");
	for (href, text, disabled) in [
		("app:settings", "Settings", false),
		("https://github.com/zerx-lab/brayer", "Source code", false),
		("app:admin", "Not allowed", true),
	] {
		let link = doc.mount_component::<Link>(stage, Link::default().href(href).disabled(disabled));
		doc.add_class(link, "b-link");
		doc.append_text(link, text);
	}
	let out = readout(doc, stage, "Nothing followed yet");
	doc.on_action::<LinkOpen>(stage, move |doc, open| {
		doc.set_text(out, &format!("Would open {}", open.href));
		true
	});
}
```
