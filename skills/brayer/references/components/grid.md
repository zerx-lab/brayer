# Data grid

> A spreadsheet of 100,000 rows

```rust
use brayer::kit::{Grid, GridEvent, GridHandle, GridModel};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L145. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

/// A made-up order book of 100,000 rows; only edited cells are stored.
#[derive(Default)]
struct Orders {
	edits: HashMap<(usize, usize), String>,
}

const HEADERS: [&str; 7] = ["id", "customer", "city", "status", "quantity", "price", "note"];

impl GridModel for Orders {
	fn rows(&self) -> usize {
		100_000
	}

	fn columns(&self) -> usize {
		HEADERS.len()
	}

	fn header(&self, col: usize) -> Header<'_> {
		Header::new(HEADERS[col])
	}

	fn cell(&self, row: usize, col: usize) -> GridCell<'_> {
		let customers = ["Ada Lovelace", "Grace Hopper", "Ken Thompson", "Radia Perlman", "Barbara Liskov"];
		let cities = ["Lisbon", "Kyoto", "Montréal", "Nairobi", "Oslo", "Valparaíso"];
		let states = ["paid", "packed", "shipped", "returned"];
		let mix = row.wrapping_mul(2_654_435_761) >> 7;
		let kind = if matches!(col, 0 | 4 | 5) { CellKind::Number } else { CellKind::Plain };
		if let Some(text) = self.edits.get(&(row, col)) {
			return GridCell::new(text.as_str(), kind);
		}
		match col {
			0 => GridCell::new((row + 1).to_string(), kind),
			1 => GridCell::new(customers[mix % customers.len()], kind),
			2 => GridCell::new(cities[mix % cities.len()], kind),
			3 => GridCell::new(states[mix % states.len()], kind),
			4 => GridCell::new((1 + mix % 40).to_string(), kind),
			5 => GridCell::new(format!("{}.{:02}", 5 + mix % 400, mix % 100), kind),
			_ => GridCell::new("", kind),
		}
	}
}

pub fn grid(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "100,000 rows: select a range, double-click to edit");
	doc.add_classes(stage, "tall flush");
	let model = Rc::new(RefCell::new(Orders::default()));
	let source: GridSource = model.clone();
	let root = doc.mount_component::<Grid>(stage, source);
	let grid = GridHandle::from_root(root);
	doc.on_action::<GridEvent>(root, move |doc, event| {
		let GridEvent::Commit { row, col, text } = event else {
			return false;
		};
		model.borrow_mut().edits.insert((*row, *col), text.clone());
		grid.refresh_rows(doc, std::slice::from_ref(&(*row..*row + 1)));
		true
	});
	grid.get_mut(doc).expect("just mounted").set_frozen(1);
	grid.refresh(doc);
	doc.after_layout(root, move |doc| {
		grid.with(doc, |grid, doc, model| grid.fit_all(doc, model));
	});
}
```
