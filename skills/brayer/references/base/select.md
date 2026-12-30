# Select

> One choice from a list that opens

```rust
use brayer::base::{Select, SelectChange, SelectOption, Time};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L1016. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a select with the app's arrow in its trigger.
fn styled_select(doc: &mut Document, parent: NodeId, props: Select) -> NodeId {
	let root = doc.mount_component::<Select>(parent, props);
	doc.add_class(root, "b-select");
	let trigger = doc.children(root)[0];
	let arrow = IconHandle::mount(Icon::Chev, doc, trigger).root;
	doc.set_attr(arrow, "aria-hidden", "true");
	root
}

pub fn select(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Type to search");
	let fruit = styled_select(
		doc,
		stage,
		Select::default()
			.label("Fruit")
			.placeholder("Choose a fruit")
			.options(vec![
				SelectOption::new("apple", "Apple"),
				SelectOption::new("banana", "Banana"),
				SelectOption::new("blueberry", "Blueberry"),
				SelectOption::new("durian", "Durian (sold out)").disabled(true),
				SelectOption::new("grape", "Grape"),
				SelectOption::new("mango", "Mango"),
			]),
	);
	doc.set_attr(fruit, "id", "base-fruit");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<SelectChange>(fruit, move |doc, change| {
		doc.set_text(out, &format!("Chose {}", change.value));
		true
	});

	let stage = demo(doc, page, "A long list scrolls to its choice");
	let hours = (0..24).flat_map(|h| [0, 30].map(|m| format!("{h:02}:{m:02}")));
	styled_select(
		doc,
		stage,
		Select::default()
			.label("Time")
			.default_value("18:30")
			.options(
				hours
					.map(|time| SelectOption::new(time.clone(), time))
					.collect(),
			),
	);

	let stage = demo(doc, page, "Disabled");
	styled_select(
		doc,
		stage,
		Select::default()
			.label("Region")
			.placeholder("No regions")
			.disabled(true),
	);
}
```
