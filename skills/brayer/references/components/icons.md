# Icons

> The built-in icon set

```rust
use brayer::kit::ToastLevel;
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/foundations.rs#L135. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// The icons a page of an app is likeliest to need.
const ICONS: &[(&str, Icon)] = &[
	("activity", Icon::Activity),
	("arrow-down", Icon::ArrowDown),
	("arrow-left", Icon::ArrowLeft),
	("arrow-right", Icon::ArrowRight),
	("arrow-up", Icon::ArrowUp),
	("bell", Icon::Bell),
	("bolt", Icon::Bolt),
	("branch", Icon::Branch),
	("bug", Icon::Bug),
	("calendar", Icon::Calendar),
	("camera", Icon::Camera),
	("chart", Icon::Chart),
	("check", Icon::Check),
	("clock", Icon::Clock),
	("code", Icon::Code),
	("copy", Icon::Copy),
	("cpu", Icon::Cpu),
	("cube", Icon::Cube),
	("database", Icon::Database),
	("download", Icon::Download),
	("eye", Icon::Eye),
	("file", Icon::File),
	("flame", Icon::Flame),
	("folder", Icon::Folder),
	("funnel", Icon::Funnel),
	("gauge", Icon::Gauge),
	("gear", Icon::Gear),
	("globe", Icon::Globe),
	("hand", Icon::Hand),
	("history", Icon::History),
	("home", Icon::Home),
	("image", Icon::Image),
	("inbox", Icon::Inbox),
	("info", Icon::Info),
	("key", Icon::Key),
	("keyboard", Icon::Keyboard),
	("layers", Icon::Layers),
	("lightbulb", Icon::Lightbulb),
	("link", Icon::Link),
	("lock", Icon::Lock),
	("map", Icon::Map),
	("message", Icon::Message),
	("mic", Icon::Mic),
	("moon", Icon::Moon),
	("package", Icon::Package),
	("palette", Icon::Palette),
	("pen", Icon::Pen),
	("pin", Icon::Pin),
	("play", Icon::Play),
	("plug", Icon::Plug),
	("puzzle", Icon::Puzzle),
	("refresh", Icon::Refresh),
	("rocket", Icon::Rocket),
	("save", Icon::Save),
	("search", Icon::Search),
	("send", Icon::Send),
	("server", Icon::Server),
	("share", Icon::Share),
	("shield", Icon::Shield),
	("sparkle", Icon::Sparkle),
	("star", Icon::Star),
	("sun", Icon::Sun),
	("tag", Icon::Tag),
	("terminal", Icon::Terminal),
	("trash", Icon::Trash),
	("user", Icon::User),
	("users", Icon::Users),
	("wand", Icon::Wand),
	("wifi", Icon::Wifi),
	("wrench", Icon::Wrench),
];

pub fn icons(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Click one to copy its name");
	for &(name, icon) in ICONS {
		let cell = element(doc, stage, Tag::Button, "icon-cell");
		IconHandle::mount(icon, doc, cell);
		ui!(retain doc, cell => <span>{name}</span>);
		doc.on(cell, EventKind::Click, move |doc, _| {
			doc.copy(name.to_owned());
			toast_level(doc, ToastLevel::Success, "Copied", name);
		});
	}
}
```
