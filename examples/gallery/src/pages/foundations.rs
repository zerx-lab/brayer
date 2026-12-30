//! What components are made of: colors, type and icons.

use brayer::{
	icons::{Icon, IconHandle},
	kit::{ToastLevel, toast_level},
	ui::{Document, EventKind, NodeId, Tag, ui},
};

use super::{demo, element};

pub fn color(doc: &mut Document, page: NodeId) {
	let families: [(&str, &[&str]); 5] = [
		("Surfaces", &["bg-1", "bg-2", "bg-3", "bg-4", "bg-5", "bg-6"]),
		("Text", &["t1", "t2", "t3", "t4"]),
		("Fills and lines", &["fill-1", "fill-2", "fill-3", "fill-4", "l1", "l2", "l3", "l4"]),
		("Meaning", &["accent", "ok", "warn", "bad", "live"]),
		("Data", &["data-0", "data-1", "data-2", "data-3", "data-4", "data-5", "data-6", "data-7"]),
	];
	for (title, tokens) in families {
		let stage = demo(doc, page, title);
		for token in tokens {
			let swatch = element(doc, stage, Tag::Div, "swatch");
			ui!(retain doc, swatch => <i style={format!("background:var(--{token})")}/>);
			ui!(retain doc, swatch => <code>{format!("--{token}")}</code>);
		}
	}
}

pub fn typography(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Headings and text");
	ui!(retain doc, stage =>
		<div class="type">
			<h1>"Heading one"</h1>
			<h2>"Heading two"</h2>
			<h3>"Heading three"</h3>
			<p>
				"Body text with "<strong>"strong"</strong>", "<em>"emphasized"</em>", "
				<mark>"marked"</mark>", "<del>"deleted"</del>" and "<code>"inline code"</code>"."
			</p>
			<blockquote>"A quotation stands apart from the text around it."</blockquote>
		</div>
	);
	let stage = demo(doc, page, "Families");
	ui!(retain doc, stage =>
		<div class="type">
			<p style="font:20px var(--sans)">"Geist: the quick brown fox, 0123456789"</p>
			<p style="font:20px var(--mono)">"Ioskeley Mono: the quick brown fox, 0123456789"</p>
			<p style="font:22px var(--hand)">"Excalifont: the quick brown fox, 0123456789"</p>
		</div>
	);
	let stage = demo(doc, page, "Scripts");
	ui!(retain doc, stage =>
		<div class="type">
			<p>"简体中文：用 DOM 和 CSS 写界面"</p>
			<p>"日本語、한국어、Ελληνικά、Русский"</p>
			<p dir="rtl">"العربية من اليمين إلى اليسار"</p>
		</div>
	);
}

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
