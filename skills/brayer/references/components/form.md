# Form

> Labeled rows with help and errors

```rust
use brayer::kit::{Button, Checkbox, FieldAction, Select, SelectOption, TextField};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L295. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// The text in the [`TextField`] at `root`.
fn text_of(doc: &Document, root: NodeId) -> String {
	let state: &<TextField as RetainedComponent>::State =
		doc.component_state::<TextField>(root).expect("a text field");
	state.field().value(doc)
}

pub fn form(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Create a project");
	doc.add_class(stage, "narrow");
	let section = rows::section(doc, stage, None);
	let name = rows::row(doc, section, "Name");
	let field = doc.mount_component::<TextField>(
		name.control,
		TextField::<()>::default().label("Name").placeholder("my-app"),
	);
	let kind = rows::row(doc, section, "Template");
	let templates = ["App", "Library", "Plugin"].map(|t| SelectOption::new(t.to_owned(), t));
	doc.mount_component::<Select>(
		kind.control,
		Select::default().label("Template").options(templates.into()).value("App".to_owned()),
	);
	let options = rows::bare(doc, section);
	doc.mount_component::<Checkbox>(
		options.control,
		Checkbox::<()>::default().label("Create a git repository").checked(true),
	);
	rows::help(doc, stage, "Names take lowercase letters, digits and dashes.");
	let create = doc.mount_component::<Button>(stage, Button::default().label("Create").accent(true));

	let name = Rc::new(name);
	let row = Rc::clone(&name);
	doc.on_action::<FieldAction>(field, move |doc, _| {
		row.set_error(doc, None);
		true
	});
	doc.on(create, EventKind::Click, move |doc, _| {
		let value = text_of(doc, field);
		let valid = !value.is_empty()
			&& value.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
		if valid {
			toast(doc, "Project created", &value);
		} else {
			name.set_error(doc, Some("Use lowercase letters, digits and dashes"));
		}
	});
}
```
