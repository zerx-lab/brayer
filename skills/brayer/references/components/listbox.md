# Listbox

> A keyboard-driven list with search

```rust
use brayer::kit::{Listbox, ListboxAction, ListboxRow, SearchField};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L224. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn listbox(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Type to search, ↑ ↓ to move, ⏎ to choose");
	doc.add_class(stage, "narrow");
	let entry = |group: &str, icon: Icon, label: &str, detail: &str| ListboxRow {
		group: group.to_owned(),
		icon: Some(icon.to_any()),
		label: label.to_owned(),
		detail: detail.to_owned(),
		..ListboxRow::default()
	};
	let entries = vec![
		entry("Files", Icon::FilePlus, "New file", "Create an empty file"),
		entry("Files", Icon::FolderOpen, "Open folder", "Show another project"),
		entry("Files", Icon::Save, "Save all", "Write every change"),
		entry("View", Icon::Sidebar, "Toggle sidebar", "Hide or show it"),
		entry("View", Icon::ZoomIn, "Zoom in", "Make everything larger"),
		entry("Help", Icon::Keyboard, "Shortcuts", "List every shortcut"),
	];
	let labels: Vec<String> = entries.iter().map(|row| row.label.clone()).collect();
	let search = doc.mount_component::<SearchField>(
		stage,
		SearchField::<()>::default().label("Search commands").placeholder("Search commands"),
	);
	let input = doc.component_state::<SearchField>(search).expect("just mounted").field().input;
	let list = doc.mount_component::<Listbox>(stage, Listbox::new(entries).input(input));
	let handle = *doc.component_state::<Listbox>(list).expect("just mounted");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<FieldAction>(search, move |doc, action| {
		if let FieldAction::Input(query) = action {
			handle.filter(doc, query);
		}
		true
	});
	doc.on_action::<ListboxAction>(list, move |doc, action| {
		if let ListboxAction::Activate(i, _) = action {
			doc.set_text(out, &labels[*i]);
		}
		true
	});
}
```
