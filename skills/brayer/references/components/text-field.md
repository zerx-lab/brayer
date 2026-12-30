# Text field

> One line of text

```rust
use brayer::kit::{FieldAction, FontField, InlineEdit, InlineEditAction, InlineSelection, SearchField, TextField};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/inputs.rs#L41. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

fn field_text(action: &FieldAction) -> String {
	match action {
		FieldAction::Input(text) => format!("Typed “{text}”"),
		FieldAction::Submit(text) => format!("Submitted “{text}”"),
		FieldAction::Escape => "Escaped".to_owned(),
	}
}

pub fn text_field(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Text");
	let name = doc.mount_component::<TextField>(
		stage,
		TextField::<()>::default().label("Name").placeholder("Your name").icon(Icon::User).clearable(true),
	);
	let out = readout(doc, stage, "Type, then press ⏎");
	echo(doc, name, out, field_text);

	let stage = demo(doc, page, "Search");
	let search = doc.mount_component::<SearchField>(
		stage,
		SearchField::<()>::default().placeholder("Find in page").keys("⌘F"),
	);
	let out = readout(doc, stage, "");
	echo(doc, search, out, field_text);

	let stage = demo(doc, page, "States");
	for field in [
		TextField::<()>::default().label("Code").mono(true).value("let x = 1;"),
		TextField::<()>::default().label("Invalid").invalid(true).value("1st table"),
		TextField::<()>::default().label("Disabled").disabled(true).value("Read only"),
		TextField::<()>::default().label("Small").sm(true).placeholder("Small"),
	] {
		doc.mount_component::<TextField>(stage, field);
	}

	let stage = demo(doc, page, "Rename in place");
	let edit = doc.mount_component::<InlineEdit>(
		stage,
		InlineEdit::<()>::default()
			.label("File name")
			.value("report-final.md")
			.selection(InlineSelection::Stem)
			.focus_on_mount(false),
	);
	let out = readout(doc, stage, "⏎ keeps the name, Esc drops it");
	echo(doc, edit, out, |action| match action {
		InlineEditAction::Input(text) => format!("Editing “{text}”"),
		InlineEditAction::Commit(text) | InlineEditAction::Blur(text) => format!("Renamed to “{text}”"),
		InlineEditAction::Cancel => "Kept the old name".to_owned(),
		InlineEditAction::Move(text, _) => format!("Renamed to “{text}”, moving on"),
	});

	let stage = demo(doc, page, "Font, with suggestions");
	doc.mount_component::<FontField>(stage, FontField::default().label("Font").value("Geist"));
}
```
