# Avatar

> A person or a workspace

```rust
use brayer::kit::{Avatar, AvatarKind, AvatarSize, Presence};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/data.rs#L265. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn avatar(doc: &mut Document, page: NodeId) {
	let people = [("AL", "Ada Lovelace"), ("GH", "Grace Hopper"), ("KT", "Ken Thompson")];
	let stage = demo(doc, page, "Presence");
	for ((initials, name), presence) in
		people.into_iter().zip([Presence::Live, Presence::Idle, Presence::Done])
	{
		doc.mount_component::<Avatar>(
			stage,
			Avatar::new(initials).seed(name).title(name).size(AvatarSize::Lg).presence(presence),
		);
	}
	let stage = demo(doc, page, "Sizes");
	for size in [AvatarSize::Xs, AvatarSize::Sm, AvatarSize::Md, AvatarSize::Lg] {
		doc.mount_component::<Avatar>(stage, Avatar::new("AL").seed("Ada Lovelace").size(size));
	}
	let stage = demo(doc, page, "Kinds");
	for kind in [AvatarKind::Account, AvatarKind::Workspace] {
		doc.mount_component::<Avatar>(
			stage,
			Avatar::new("B").seed("Brayer").kind(kind).size(AvatarSize::Lg).label("Brayer"),
		);
	}
	doc.mount_component::<Avatar>(
		stage,
		Avatar::new("B")
			.seed("Brayer")
			.kind(AvatarKind::Disc)
			.size(AvatarSize::Lg)
			.label("Brayer")
			.class("disc"),
	);
}
```
