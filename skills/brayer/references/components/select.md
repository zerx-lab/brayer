# Select

> One of many choices

```rust
use brayer::kit::{Combo, ComboAction, Select, SelectAction, SelectOption};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L217. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Shows what `node`'s actions say, as `text` words them.
fn echo<A: 'static>(
	doc: &mut Document,
	node: NodeId,
	out: NodeId,
	text: impl Fn(&A) -> String + 'static,
) {
	doc.on_action::<A>(node, move |doc, action| {
		doc.set_text(out, &text(action));
		true
	});
}

pub fn select(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Select");
	let encodings = vec![
		SelectOption::new("UTF-8".to_owned(), "UTF-8"),
		SelectOption::new("UTF-16".to_owned(), "UTF-16").detail("little endian"),
		SelectOption::new("Latin-1".to_owned(), "Latin-1"),
		SelectOption::new("Big5".to_owned(), "Big5").disabled(true),
	];
	let encoding = doc.mount_component::<Select>(
		stage,
		Select::default().label("Encoding").options(encodings).value("UTF-8".to_owned()),
	);
	let out = readout(doc, stage, "UTF-8");
	echo(doc, encoding, out, |SelectAction::Change(value)| value.clone());

	let stage = demo(doc, page, "Placeholder, small and disabled");
	let tables = || ["users", "orders"].map(|t| SelectOption::new(t.to_owned(), t)).to_vec();
	for select in [
		Select::default().label("Table").placeholder("Choose a table…").options(tables()),
		Select::default().label("Small").sm(true).options(tables()).value("users".to_owned()),
		Select::default().label("Disabled").disabled(true).options(tables()).value("users".to_owned()),
	] {
		doc.mount_component::<Select>(stage, select);
	}

	let stage = demo(doc, page, "Combo: type or choose");
	let combo = doc.mount_component::<Combo>(
		stage,
		Combo::default()
			.label("Type")
			.value("TEXT")
			.suggestions(strings(["INTEGER", "TEXT", "VARCHAR(255)", "BLOB"])),
	);
	let out = readout(doc, stage, "TEXT");
	echo(doc, combo, out, |ComboAction::Change(value)| value.clone());
}
```
