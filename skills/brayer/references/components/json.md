# JSON tree

> A foldable JSON value

```rust
use brayer::kit::{JsonAction, JsonTree};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L199. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn json(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Click to fold; each row copies its value or path");
	let value: Json = r#"{
		"name": "gallery",
		"platforms": ["macos", "windows", "linux", "web", "ios", "android"],
		"window": { "width": 1440, "height": 900, "resizable": true },
		"parent": null,
		"pi": 3.14159
	}"#
	.parse()
	.expect("valid JSON");
	let tree = doc.mount_component::<JsonTree>(
		stage,
		JsonTreeProps { label: "App manifest", value: &value },
	);
	doc.on_action::<JsonAction>(tree, |doc, action| {
		let JsonAction::Copy(text) = action else {
			return false;
		};
		doc.copy(text.clone());
		toast(doc, "Copied", text);
		true
	});
}
```
