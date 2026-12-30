# Editor

> Source code, behind the cargo feature editor

```rust
use brayer::base::{Button, Editor, EditorChange, Diagnostic};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L427. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

const RUST: &str = "\
/// The area of each shape that has one.
fn areas(shapes: &[Shape]) -> Vec<f64> {
	let mut areas = Vec::new();
	for shape in shapes {
		if let Some(area) = shape.area() {
			areas.push(aera);
		}
	}
	areas
}

const JSON: &str = r#"{
  "name": "brayer",
  "description": "Native UI for Rust: a retained DOM, CSS and a GPU renderer, without a web view.",
  "features": ["editor"]
}

pub fn editor(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Rust, with a mistake marked");
	let props = Editor::default()
		.label("Rust source")
		.language("rust")
		.hard_tabs(true)
		.default_value(RUST);
	let rust = doc.mount_component::<Editor>(stage, props);
	doc.add_class(rust, "b-editor");
	if let Some(at) = RUST.find("aera") {
		let mistake = Diagnostic::error(at..at + 4, "cannot find value `aera` in this scope");
		Editor::set_diagnostics(doc, rust, vec![mistake]);
	}
	let out = readout(doc, stage, "Not edited yet");
	doc.on_action::<EditorChange>(rust, move |doc, change| {
		let lines = Editor::value_of(doc, change.target).map_or(0, |text| text.lines().count());
		doc.set_text(out, &format!("{lines} lines"));
		true
	});
	let find = text_button(doc, stage, Button::default(), "Find");
	doc.on(find, EventKind::Click, move |doc, _| Editor::open_find(doc, rust, false));

	let stage = demo(doc, page, "Read-only, with long lines wrapped");
	let props = Editor::default()
		.label("Package description")
		.language("json")
		.read_only(true)
		.wrap(true)
		.default_value(JSON);
	let json = doc.mount_component::<Editor>(stage, props);
	doc.add_class(json, "b-editor");
	doc.add_class(json, "short");
}
```
