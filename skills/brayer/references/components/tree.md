# Tree

> A filterable hierarchy

```rust
use brayer::kit::{TreeAction, TreeItem, TreePane};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L167. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
const COLUMNS: [Column<'static>; 4] = [
	Column { label: "Project", class: "", width: None, grow: 1.0, align: Align::Start, sortable: true },
	Column { label: "Language", class: "", width: Some(110.0), grow: 0.0, align: Align::Start, sortable: true },
	Column { label: "Stars", class: "", width: Some(80.0), grow: 0.0, align: Align::End, sortable: true },
	Column { label: "Coverage", class: "", width: Some(96.0), grow: 0.0, align: Align::End, sortable: true },
];

const fn table_props(sorted: Option<(usize, SortDirection)>) -> TableProps<'static> {
	TableProps { columns: &COLUMNS, stride: 32.0, row_count: 1_000, sorted, label: "Projects" }
}

pub fn tree(doc: &mut Document, page: NodeId) {
	let file = |id: &str, icon| TreeItem::new(id, id.rsplit('/').next().unwrap_or(id)).icon(icon);
	let items = vec![
		file("crates", Icon::Folder).open(true).children(vec![
			file("crates/brayer", Icon::Folder).open(true).children(vec![
				file("crates/brayer/lib.rs", Icon::FileCode).badge("2"),
				file("crates/brayer/Cargo.toml", Icon::File),
			]),
		]),
		file("examples", Icon::Folder).meta("2").children(vec![
			file("examples/gallery", Icon::Folder),
			file("examples/hello", Icon::Folder),
		]),
		file("LICENSE", Icon::File),
		file("README.md", Icon::Markdown),
	];
	let stage = demo(doc, page, "Files, with a filter");
	doc.add_class(stage, "tall");
	let tree = brayer::kit::Tree::default().label("Files").items(items).selected("README.md");
	let pane = doc.mount_component::<TreePane>(
		stage,
		TreePane::default().placeholder("Filter files").tree(tree),
	);
	let out = readout(doc, stage, "README.md");
	doc.on_action::<TreeAction>(pane, move |doc, action| {
		if let TreeAction::Select(id) | TreeAction::Activate(id) = action {
			doc.set_text(out, id);
		}
		true
	});
}
```
