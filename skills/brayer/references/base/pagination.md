# Pagination

> Steps through numbered pages

```rust
use brayer::base::{Pagination, PaginationChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L243. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn pagination(doc: &mut Document, page: NodeId) {
	for (title, count, siblings) in [("Nine pages", 9, 1), ("More around the current one", 40, 2)] {
		let stage = demo(doc, page, title);
		let pages = doc.mount_component::<Pagination>(
			stage,
			Pagination::default()
				.count(count)
				.siblings(siblings)
				.default_page(5),
		);
		doc.add_class(pages, "b-pages");
		let out = readout(doc, stage, "Page 5");
		doc.on_action::<PaginationChange>(pages, move |doc, change| {
			doc.set_text(out, &format!("Page {}", change.page));
			true
		});
	}
}
```
