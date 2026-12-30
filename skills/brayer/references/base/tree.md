# Tree

> Items within items

```rust
use brayer::base::{Tree, TreeChange, TreeItem};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L887. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn tree(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Arrow keys open, close and move");
	let items = vec![
		TreeItem::new("src", "src").children(vec![
			TreeItem::new("components", "components")
				.children(vec![TreeItem::new("button", "button.rs"), TreeItem::new("tree", "tree.rs")]),
			TreeItem::new("lib", "lib.rs"),
		]),
		TreeItem::new("styles", "styles").children(vec![TreeItem::new("css", "button.css")]),
		TreeItem::new("cargo", "Cargo.toml"),
	];
	let files = doc.mount_component::<Tree>(
		stage,
		Tree::default()
			.items(items)
			.label("Files")
			.default_value("tree")
			.default_expanded(vec!["src".to_owned(), "components".to_owned()]),
	);
	doc.add_class(files, "b-tree");
	let out = readout(doc, stage, "Chose tree");
	doc.on_action::<TreeChange>(files, move |doc, change| {
		if let TreeChange::Select { value, .. } = change {
			doc.set_text(out, &format!("Chose {value}"));
		}
		true
	});
}
```
