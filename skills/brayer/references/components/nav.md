# Navigation list

> Groups and rows of a sidebar

```rust
use brayer::kit::{NavGroup, NavGroupAction, NavRow};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/navigation.rs#L105. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn nav(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Groups fold; their counts stay");
	doc.add_class(stage, "narrow");
	/// Label, icon and count.
	type Row = (&'static str, Icon, &'static str);
	let groups: [(&str, &[Row]); 2] = [
		("Library", &[
			("Recent", Icon::Clock, "8"),
			("Starred", Icon::Star, "3"),
			("Archive", Icon::Package, ""),
		]),
		("Team", &[("Members", Icon::Users, "14"), ("Billing", Icon::Cart, "")]),
	];
	for (label, rows) in groups {
		let root = doc.mount_component::<NavGroup>(stage, NavGroup::default().key(label).label(label));
		let group = *doc.component_state::<NavGroup>(root).expect("just mounted");
		group.set_count(doc, rows.len());
		doc.on_action::<NavGroupAction>(root, move |doc, action| {
			if let NavGroupAction::Toggle(collapsed) = action {
				group.set_collapsed(doc, *collapsed);
			}
			true
		});
		for &(label, icon, meta) in rows {
			let row = doc.mount_component::<NavRow>(
				group.items,
				NavRow::default().id(label).icon(icon).label(label).meta(meta),
			);
			doc.on(row, EventKind::Click, move |doc, _| {
				let handle = *doc.component_state::<NavRow>(row).expect("mounted");
				let on = doc.has_class(row, "on");
				handle.set_on(doc, !on);
			});
		}
	}
}
```
