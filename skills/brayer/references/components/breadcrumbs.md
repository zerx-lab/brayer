# Breadcrumbs

> The path to a place

```rust
use brayer::kit::{Breadcrumb, Breadcrumbs, BreadcrumbsAction};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/navigation.rs#L40. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn breadcrumbs(doc: &mut Document, page: NodeId) {
	const PATH: [&str; 6] = ["Home", "Projects", "Brayer", "examples", "gallery", "main.rs"];
	let props = |at: usize, max: usize| {
		let crumbs = PATH[..=at].iter().enumerate().map(|(i, label)| Breadcrumb {
			label:      (*label).to_owned(),
			selectable: i != at,
			current:    i == at,
			arrive:     false,
		});
		Breadcrumbs::<()>::default().label("Path").items(crumbs.collect()).max(max)
	};
	for (title, at, max) in [("Click to go up", 3, 10), ("Folded in the middle", 5, 4)] {
		let stage = demo(doc, page, title);
		let crumbs = doc.mount_component::<Breadcrumbs>(stage, props(at, max));
		doc.on_action::<BreadcrumbsAction>(crumbs, move |doc, BreadcrumbsAction::Select(i)| {
			doc.patch_component::<Breadcrumbs>(crumbs, props(*i, max));
			true
		});
	}
}
```
