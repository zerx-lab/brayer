# Table

> Rows under headers that sort

```rust
use brayer::base::{Table, TableColumn, TableSort, TableSortChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L739. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn table(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Press a header to sort");
	let files = doc.mount_component::<Table>(
		stage,
		Table::default()
			.label("Files")
			.columns(vec![
				TableColumn::new("name", "Name").sortable(),
				TableColumn::new("size", "Size").sortable(),
			])
			.default_sort(TableSort { key: "name".to_owned(), descending: false }),
	);
	doc.add_class(files, "b-table");
	let body = Table::body(doc, files).expect("just mounted");
	file_rows(doc, body, false, false);
	doc.on_action::<TableSortChange>(files, move |doc, change| {
		file_rows(doc, body, change.sort.key == "size", change.sort.descending);
		true
	});
}
```
