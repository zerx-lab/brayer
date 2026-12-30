# Grid layout

> Tiles dragged and resized into place

```rust
use brayer::base::{GridArea, GridLayout, GridLayoutChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L949. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn grid_layout(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Drag a tile, or its corner");
	let areas = vec![
		GridArea::new("Revenue", (0, 0), (3, 2)).min_span(2, 1),
		GridArea::new("Orders", (3, 0), (3, 1)),
		GridArea::new("Visitors", (3, 1), (3, 1)),
		GridArea::new("Locked", (0, 2), (2, 1)).locked(),
	];
	let names: Vec<_> = areas.iter().map(|area| area.id.clone()).collect();
	let board = doc.mount_component::<GridLayout>(
		stage,
		GridLayout::default()
			.areas(areas)
			.columns(6)
			.row_height(56.0)
			.label("Dashboard"),
	);
	doc.add_class(board, "b-grid");
	for name in names {
		if let Some(content) = GridLayout::content(doc, board, &name) {
			doc.append_text(content, &name);
		}
	}
	let out = readout(doc, stage, "Nothing moved yet");
	doc.on_action::<GridLayoutChange>(board, move |doc, change| {
		let places: Vec<_> = change
			.areas
			.iter()
			.map(|area| format!("{} {}:{}", area.id, area.col, area.row))
			.collect();
		doc.set_text(out, &places.join(" · "));
		true
	});
}
```
