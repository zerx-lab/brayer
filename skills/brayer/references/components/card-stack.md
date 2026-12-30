# Card stack

> Cards in depth

```rust
use brayer::kit::CardStack;
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L354. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn card_stack(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Click a card behind to bring it forward");
	doc.add_class(stage, "deck");
	let root = doc.mount_component::<CardStack>(stage, CardStack::default().front(2));
	let cards: Vec<NodeId> = ["Draft", "Review", "Approve", "Release", "Announce"]
		.into_iter()
		.enumerate()
		.map(|(i, title)| {
			let card = element(doc, root, Tag::Div, "kit-stack-card deck-card");
			ui!(retain doc, card => <span class="dim">{format!("Step {}", i + 1)}</span>);
			ui!(retain doc, card => <strong>{title}</strong>);
			card
		})
		.collect();
	deck::arrange(doc, root, &cards, 2);
	doc.on(root, EventKind::Click, move |doc, ev| {
		if let Some(i) = deck::card_at(doc, root, ev.target) {
			deck::arrange(doc, root, &cards, i);
		}
	});
}
```
