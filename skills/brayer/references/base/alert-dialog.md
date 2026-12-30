# Alert dialog

> A dialog that wants an answer

```rust
use brayer::base::{Button, Dialog, DialogKind};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L350. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

/// Mounts a button that opens a dialog with a title, a line and its answers.
fn asks(
	doc: &mut Document,
	parent: NodeId,
	kind: DialogKind,
	[open, title, text]: [&str; 3],
	answers: &[&str],
) {
	let trigger = text_button(doc, parent, Button::default(), open);
	let dialog = doc.mount_component::<Dialog>(
		parent,
		Dialog::default().trigger(trigger).kind(kind).label(title),
	);
	doc.add_class(dialog, "b-dialog");
	let popup = doc.children(dialog)[0];
	let heading = element(doc, popup, Tag::H2, "b-title");
	doc.append_text(heading, title);
	let body = element(doc, popup, Tag::P, "b-text");
	doc.append_text(body, text);
	let row = element(doc, popup, Tag::Div, "b-answers");
	for answer in answers {
		let button = text_button(doc, row, Button::default(), answer);
		doc.on(button, EventKind::Click, move |doc, _| Dialog::set_open(doc, dialog, false));
	}
}

pub fn alert_dialog(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "A press outside does not close it");
	let text = ["Delete", "Delete this board?", "This cannot be undone."];
	asks(doc, stage, DialogKind::Alert, text, &["Cancel", "Delete"]);
}
```
