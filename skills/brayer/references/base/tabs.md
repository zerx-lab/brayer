# Tabs

> Panels that take turns

```rust
use brayer::base::{Tab, TabList, TabPanel, Tabs};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L222. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn tabs(doc: &mut Document, page: NodeId) {
	for (title, manual) in [("Arrow keys choose", false), ("Arrow keys move, Enter chooses", true)] {
		let stage = demo(doc, page, title);
		let tabs = doc.mount_component::<Tabs>(stage, Tabs::default().manual(manual));
		doc.add_class(tabs, "b-tabs");
		let list = doc.mount_component::<TabList>(tabs, TabList::default().label(title));
		for (name, text, disabled) in [
			("Overview", "What changed this week.", false),
			("Activity", "Three people edited this.", false),
			("Billing", "", true),
			("Settings", "Notifications and access.", false),
		] {
			let tab = doc.mount_component::<Tab>(list, Tab::default().value(name).disabled(disabled));
			doc.append_text(tab, name);
			let panel =
				doc.mount_component::<TabPanel>(tabs, TabPanel::default().value(name).label(name));
			doc.append_text(panel, text);
		}
	}
}
```
