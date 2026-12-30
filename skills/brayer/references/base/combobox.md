# Combobox

> A choice found by typing

```rust
use brayer::base::{Combobox, ComboboxChange, SelectOption};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L660. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn combobox(doc: &mut Document, page: NodeId) {
	let cities = [
		"Amsterdam",
		"Barcelona",
		"Berlin",
		"Copenhagen",
		"Dublin",
		"Helsinki",
		"Lisbon",
		"London",
		"Madrid",
		"Oslo",
		"Paris",
		"Prague",
		"Rome",
		"Stockholm",
		"Vienna",
		"Zurich",
	];
	let stage = demo(doc, page, "Type to find a city");
	let options = cities
		.map(|city| SelectOption::new(city.to_lowercase(), city).disabled(city == "Oslo"))
		.to_vec();
	let city = doc.mount_component::<Combobox>(
		stage,
		Combobox::default()
			.options(options)
			.label("City")
			.placeholder("City")
			.empty("No such city"),
	);
	doc.add_class(city, "b-combobox");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<ComboboxChange>(city, move |doc, change| {
		if change.value.is_empty() {
			doc.set_text(out, "Nothing chosen");
		} else {
			doc.set_text(out, &format!("Chose {}", change.value));
		}
		true
	});
}
```
