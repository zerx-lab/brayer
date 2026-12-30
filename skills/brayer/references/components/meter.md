# Meter

> A share of a whole

```rust
use brayer::kit::{Button, Meter};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L326. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn meter(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Levels");
	for (label, value, level) in [
		("Memory", 0.42, None),
		("Disk", 0.78, Some(MeterLevel::Warn)),
		("CPU", 0.96, Some(MeterLevel::Bad)),
	] {
		let line = element(doc, stage, Tag::Div, "meter-line");
		ui!(retain doc, line => <span>{label}</span>);
		let mut meter = Meter::new(label, value).size(MeterSize::Large);
		if let Some(level) = level {
			meter = meter.level(level);
		}
		doc.mount_component::<Meter>(line, meter);
		ui!(retain doc, line => <span class="dim">{format!("{:.0}%", value * 100.0)}</span>);
	}
	let stage = demo(doc, page, "Animated");
	let line = element(doc, stage, Tag::Div, "meter-line");
	let root = doc.mount_component::<Meter>(line, Meter::new("Upload", 0.1).size(MeterSize::Large));
	let handle = *doc.component_state::<Meter>(root).expect("just mounted");
	let more = doc.mount_component::<Button>(stage, Button::default().label("Add 20%"));
	let value = Cell::new(0.1);
	doc.on(more, EventKind::Click, move |doc, _| {
		value.set(if value.get() > 0.95 { 0.1 } else { f64::min(value.get() + 0.2, 1.0) });
		handle.set_value(doc, value.get());
	});
}
```
