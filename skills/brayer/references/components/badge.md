# Badge and chip

> Counts, labels and tones

```rust
use brayer::kit::{Badge, Chip, ChipAction, ChipTone};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L298. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn badge(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Badges");
	for text in ["3", "99+", "New"] {
		doc.mount_component::<Badge>(stage, text);
	}
	let stage = demo(doc, page, "Chip tones");
	for (label, tone) in [
		("Neutral", ChipTone::Neutral),
		("Accent", ChipTone::Accent),
		("Success", ChipTone::Success),
		("Warning", ChipTone::Warning),
		("Danger", ChipTone::Danger),
	] {
		doc.mount_component::<Chip>(stage, Chip::default().label(label).tone(tone));
	}
	let stage = demo(doc, page, "Dismissable");
	for label in ["rust", "gpu", "css"] {
		let chip = doc.mount_component::<Chip>(
			stage,
			Chip::default().label(label).icon(Icon::Tag).dismissable(format!("Remove {label}")),
		);
		doc.on_action::<ChipAction>(chip, move |doc, ChipAction::Dismiss| {
			doc.remove(chip);
			true
		});
	}
}
```
