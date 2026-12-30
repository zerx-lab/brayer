# Pager

> Moves through pages

```rust
use brayer::kit::{PageAction, Pager, PagerKind};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/navigation.rs#L61. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn pager(doc: &mut Document, page: NodeId) {
	const LAST: usize = 9;
	const SIZE: u64 = 25;
	/// The page an action leads to, from page `at`.
	fn turn(action: &PageAction, at: usize) -> usize {
		match action {
			PageAction::First => 0,
			PageAction::Previous => at.saturating_sub(1),
			PageAction::Next | PageAction::More => (at + 1).min(LAST),
			PageAction::Last => LAST,
			PageAction::Page(n) => *n,
		}
	}

	let stage = demo(doc, page, "Range");
	let root =
		doc.mount_component::<Pager>(stage, Pager::<()>::default().kind(PagerKind::Range));
	let handle = Pager::handle(doc, root).expect("just mounted");
	let show = move |doc: &mut Document, at: usize| {
		let first = at as u64 * SIZE;
		handle.set_range(doc, first + 1, first + SIZE, (LAST as u64 + 1) * SIZE);
	};
	show(doc, 0);
	let at = Cell::new(0);
	doc.on_action::<PageAction>(root, move |doc, action| {
		at.set(turn(action, at.get()));
		show(doc, at.get());
		true
	});

	for (title, kind) in [("Pages", PagerKind::Pages), ("Dots", PagerKind::Dots)] {
		let stage = demo(doc, page, title);
		let props =
			move |at: usize| Pager::<()>::default().kind(kind).pages((0..=LAST).collect(), at);
		let root = doc.mount_component::<Pager>(stage, props(0));
		let at = Cell::new(0);
		doc.on_action::<PageAction>(root, move |doc, action| {
			at.set(turn(action, at.get()));
			doc.patch_component::<Pager>(root, props(at.get()));
			true
		});
	}
}
```
