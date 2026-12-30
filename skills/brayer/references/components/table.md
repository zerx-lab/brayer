# Table

> Sortable rows, drawn as they scroll into view

```rust
use brayer::kit::Table;
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L55. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Name, language, stars and share of a made-up project.
type Project = (String, &'static str, u32, f32);

fn projects() -> Vec<Project> {
	let words = ["amber", "birch", "cedar", "delta", "ember", "fjord", "grove", "harbor"];
	let kinds = ["cli", "ui", "db", "net", "fs"];
	let languages = ["Rust", "Swift", "Kotlin", "TypeScript"];
	(0..1_000_usize)
		.map(|i| {
			let name = format!("{}-{}-{i:03}", words[i % words.len()], kinds[i % kinds.len()]);
			let stars = (i * 7_919 % 48_611) as u32;
			(name, languages[i * 31 % 7 % languages.len()], stars, (i * 613 % 1_000) as f32 / 10.0)
		})
		.collect()
}

const COLUMNS: [Column<'static>; 4] = [
	Column { label: "Project", class: "", width: None, grow: 1.0, align: Align::Start, sortable: true },
	Column { label: "Language", class: "", width: Some(110.0), grow: 0.0, align: Align::Start, sortable: true },
	Column { label: "Stars", class: "", width: Some(80.0), grow: 0.0, align: Align::End, sortable: true },
	Column { label: "Coverage", class: "", width: Some(96.0), grow: 0.0, align: Align::End, sortable: true },
];

const fn table_props(sorted: Option<(usize, SortDirection)>) -> TableProps<'static> {
	TableProps { columns: &COLUMNS, stride: 32.0, row_count: 1_000, sorted, label: "Projects" }
}

pub fn table(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "1,000 rows: click a heading to sort");
	doc.add_classes(stage, "tall flush table");
	let rows = Rc::new(RefCell::new(projects()));
	let root = doc.mount_component::<Table>(stage, table_props(None));
	let table = doc.component_state::<Table>(root).expect("just mounted").clone();
	let columns = Rc::clone(&table.columns);
	let shown = Rc::clone(&rows);
	doc.on_item_demand(table.body, move |doc, list| {
		let (shown, columns) = (&shown, &columns);
		doc.bind_item_rows(list, |doc, i, _, old| {
			let node = old.unwrap_or_else(|| {
				let node = doc.create(Tag::Div);
				doc.add_class(node, "table-row");
				row(doc, node);
				for &column in columns.iter() {
					let slot = element(doc, node, Tag::Div, "table-cell");
					cell(doc, slot, column);
				}
				node
			});
			let (name, language, stars, coverage) = &shown.borrow()[i];
			let texts = [name.clone(), (*language).to_owned(), stars.to_string(), format!("{coverage:.1}%")];
			for (slot, text) in doc.children(node).to_vec().into_iter().zip(texts) {
				doc.set_text(slot, &text);
			}
			node
		});
	});
	doc.on_action::<TableAction>(root, move |doc, action| {
		let TableAction::Sort(column, direction) = *action else {
			return false;
		};
		rows.borrow_mut().sort_by(|a, b| {
			let order = match column {
				0 => a.0.cmp(&b.0),
				1 => a.1.cmp(b.1),
				2 => a.2.cmp(&b.2),
				_ => a.3.partial_cmp(&b.3).unwrap_or(Ordering::Equal),
			};
			if direction == SortDirection::Descending { order.reverse() } else { order }
		});
		doc.patch_component::<Table>(root, table_props(Some((column, direction))));
		doc.refresh_item_demand(table.body);
		true
	});
}
```
