# Time field

> A time of day, part by part

```rust
use brayer::base::{Time, TimeField, TimeFieldChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L847. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn time_field(doc: &mut Document, page: NodeId) {
	let start = Time::new(9, 30, 0).unwrap_or_default();
	for (title, props) in [
		("24 hours", TimeField::default()),
		("12 hours, with seconds", TimeField::default().twelve_hour(true).seconds(true)),
	] {
		let stage = demo(doc, page, title);
		let field = doc.mount_component::<TimeField>(stage, props.label(title).default_value(start));
		doc.add_class(field, "b-time");
		let out = readout(doc, stage, &start.to_string());
		doc.on_action::<TimeFieldChange>(field, move |doc, change| {
			doc.set_text(out, &change.value.to_string());
			true
		});
	}
}
```
