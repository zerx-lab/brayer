# Tabs

> Switches between views

```rust
use brayer::kit::{Tab, Tabs, TabsAction};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/navigation.rs#L16. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn tabs(doc: &mut Document, page: NodeId) {
	let props = |selected: &str| {
		Tabs::<()>::default().label("Project").selected(selected).tabs(vec![
			Tab::new("Code", "Code").icon(Icon::Code),
			Tab::new("Issues", "Issues").icon(Icon::Issue).badge("12"),
			Tab::new("Pull requests", "Pull requests").icon(Icon::PullRequest),
			Tab::new("Settings", "Settings").disabled(true),
		])
	};
	for (title, vertical) in [("Horizontal", false), ("Vertical", true)] {
		let stage = demo(doc, page, title);
		let tabs = doc.mount_component::<Tabs>(stage, props("Code").vertical(vertical));
		let out = readout(doc, stage, "Code");
		doc.on_action::<TabsAction>(tabs, move |doc, action| {
			let TabsAction::Select(value) = action else {
				return false;
			};
			doc.patch_component::<Tabs>(tabs, props(value).vertical(vertical));
			doc.set_text(out, value);
			true
		});
	}
}
```
