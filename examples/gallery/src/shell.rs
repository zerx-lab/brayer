//! The frame around every page: the sidebar (a drawer on a phone), the bar
//! with the page's name, the command palette and the theme choice.

use brayer::{
	base::{Toggle, ToggleChange},
	icons::{AnyIcon, Icon},
	kit::{
		IconButton, Kbds, NavRow, Palette, PaletteHandle, PaletteRow, PaletteSource, Segmented,
		SegmentedAction, Theme,
	},
	ui::{Document, EventKind, Key, NodeId, ui},
};

use crate::pages::{self, PAGES, Page};

/// The shell's nodes and choices, kept on `<body>`.
struct Shell {
	app:     NodeId,
	view:    NodeId,
	group:   NodeId,
	title:   NodeId,
	rows:    Vec<(&'static str, NodeId)>,
	/// The kit's list of pages and Base's, and the buttons that show them.
	lists:   [NodeId; 2],
	tabs:    [NodeId; 2],
	palette: PaletteHandle,
	/// The theme the user pinned; `None` follows the system.
	pinned:  Option<Theme>,
	/// The system's appearance, for when the pin is removed.
	system:  Theme,
}

/// Every page as a palette row.
struct Demos;

impl PaletteSource for Demos {
	fn rows(&self, _doc: &Document, _query: &str) -> Vec<PaletteRow> {
		PAGES
			.iter()
			.map(|page| PaletteRow {
				group: page.section(),
				icon: Some(page.icon.to_any()),
				detail: page.about.to_owned(),
				..PaletteRow::new(page.title, |doc, _| show(doc, page))
			})
			.collect()
	}
}

/// Builds the shell and opens the page with `id`, else the first.
pub fn mount(doc: &mut Document, id: &str) {
	let body = doc.body();
	let [mut app, mut scrim, mut head, mut logo, mut search, mut library, mut foot] =
		[NodeId::default(); 7];
	let mut lists = [NodeId::default(); 2];
	let [kit, base] = &mut lists;
	let [mut menu, mut group, mut title, mut view] = [NodeId::default(); 4];
	ui!(retain doc, body =>
		<div id="app" class="app" ref={&mut app}>
			<div class="scrim" ref={&mut scrim}/>
			<aside class="side">
				<div class="side-head" ref={&mut head}>
					<span class="logo" ref={&mut logo}/>
					<strong>"Brayer"</strong>
				</div>
				<button id="search" class="side-search" ref={&mut search}>
					<i:search/>
					<span>"Search demos"</span>
				</button>
				<div class="side-library" role="group" aria-label="Library" ref={&mut library}/>
				<nav class="side-nav" aria-label="Components" ref={kit}/>
				<nav class="side-nav" aria-label="Base" ref={base}/>
				<div class="side-foot" ref={&mut foot}/>
			</aside>
			<main class="main">
				<header class="bar">
					<div class="bar-menu" ref={&mut menu}/>
					<span class="crumb" ref={&mut group}/>
					<i:chev-r/>
					<strong id="crumb-page" ref={&mut title}/>
				</header>
				<div id="view" class="view" ref={&mut view}/>
			</main>
		</div>
	);

	let mark = include_str!("../../../assets/logo/mark-mono.svg");
	let mark = AnyIcon::leak("brayer".to_owned(), mark.to_owned()).expect("the logo is an icon");
	doc.mount_component::<AnyIcon>(logo, mark);

	// Beside the page the sidebar shows unless `nav-closed`; over it, on a
	// phone, only while `nav-open`.
	for (parent, id, label, show) in
		[(head, "collapse", "Hide sidebar", false), (menu, "menu", "Show sidebar", true)]
	{
		let button = doc.mount_component::<IconButton>(
			parent,
			IconButton::default().icon(Icon::Sidebar).label(label),
		);
		doc.set_attr(button, "id", id);
		doc.on(button, EventKind::Click, move |doc, _| {
			doc.toggle_class(app, "nav-open", show);
			doc.toggle_class(app, "nav-closed", !show);
		});
	}
	doc.on(scrim, EventKind::Click, move |doc, _| doc.remove_class(app, "nav-open"));

	doc.mount_component::<Kbds>(search, Kbds::default().keys(&["⌘", "K"]));
	doc.on(search, EventKind::Click, move |doc, _| open_palette(doc));
	doc.on(body, EventKind::KeyDown, move |doc, ev| {
		if ev.mods.primary && ev.key == Some(Key::Char('k')) {
			open_palette(doc);
			ev.prevent();
		}
	});

	let tabs = [("library-kit", "Components"), ("library-base", "Base")].map(|(id, name)| {
		let tab = doc.mount_component::<Toggle>(library, Toggle::default().pressed(false));
		doc.set_attr(tab, "id", id);
		doc.append_text(tab, name);
		tab
	});
	doc.on_action::<ToggleChange>(library, move |doc, change| {
		show_library(doc, change.target == tabs[1]);
		true
	});

	let mut rows = Vec::with_capacity(PAGES.len());
	let mut heading = "";
	for page in PAGES {
		let nav = lists[usize::from(page.is_base())];
		if page.group != heading {
			heading = page.group;
			let label = doc.create(brayer::ui::Tag::Div);
			doc.add_class(label, "side-group");
			doc.append(nav, label);
			doc.append_text(label, heading);
		}
		let row = doc.mount_component::<NavRow>(
			nav,
			NavRow::default().id(page.id).icon(page.icon).label(page.title),
		);
		doc.set_attr(row, "id", format!("nav-{}", page.id));
		doc.on(row, EventKind::Click, move |doc, _| show(doc, page));
		rows.push((page.id, row));
	}

	let theme = doc.mount_component::<Segmented>(
		foot,
		Segmented::default()
			.class("mode-seg")
			.icon_option("system", Icon::Monitor, "System")
			.icon_option("light", Icon::Sun, "Light")
			.icon_option("dark", Icon::Moon, "Dark")
			.value("system"),
	);
	doc.set_attr(theme, "id", "theme");
	doc.on_action::<SegmentedAction>(theme, move |doc, action| {
		let SegmentedAction::Select(value) = action;
		pin_theme(doc, match value.as_str() {
			"light" => Some(Theme::Light),
			"dark" => Some(Theme::Dark),
			_ => None,
		});
		true
	});

	let palette = doc.mount_component::<Palette>(
		body,
		Palette::new(Demos).placeholder("Search demos").label("Search demos"),
	);
	let palette = doc
		.component_state::<Palette>(palette)
		.expect("just mounted")
		.handle();

	doc.set_state(body, Shell {
		app,
		view,
		group,
		title,
		rows,
		lists,
		tabs,
		palette,
		pinned: None,
		system: Theme::Light,
	});
	show(doc, pages::find(id).unwrap_or(&PAGES[0]));
}

/// Hides the sidebar until the bar's button shows it.
pub fn hide_sidebar(doc: &mut Document) {
	let app = shell(doc).app;
	doc.add_class(app, "nav-closed");
}

fn shell(doc: &Document) -> &Shell {
	doc.state::<Shell>(doc.body()).expect("the shell is mounted")
}

/// Lists Base's pages in the sidebar, or the kit's.
fn show_library(doc: &mut Document, base: bool) {
	let Shell { lists, tabs, .. } = *shell(doc);
	for (i, (list, tab)) in lists.into_iter().zip(tabs).enumerate() {
		let on = i == usize::from(base);
		doc.set_attr(list, "hidden", !on);
		doc.patch_component::<Toggle>(tab, Toggle::default().pressed(on));
	}
}

/// Replaces the view with `page`; what the last page owned (timers, state)
/// goes with its nodes.
fn show(doc: &mut Document, page: &'static Page) {
	let Shell { app, view, group, title, ref rows, .. } = *shell(doc);
	let rows = rows.clone();
	for old in doc.children(view).to_vec() {
		doc.remove(old);
	}
	show_library(doc, page.is_base());
	doc.set_text(group, &page.section());
	doc.set_text(title, page.title);
	for (id, row) in rows {
		doc.toggle_class(row, "on", id == page.id);
		if id == page.id {
			doc.set_attr(row, "aria-current", "page");
		} else {
			doc.remove_attr(row, "aria-current");
		}
	}
	doc.remove_class(app, "nav-open");
	doc.set_scroll(view, 0.0, 0.0);
	(page.build)(doc, view, page);
}

fn open_palette(doc: &mut Document) {
	let palette = shell(doc).palette;
	palette.open(doc);
}

fn pin_theme(doc: &mut Document, pinned: Option<Theme>) {
	let body = doc.body();
	let shell = doc.state_mut::<Shell>(body).expect("the shell is mounted");
	shell.pinned = pinned;
	let theme = pinned.unwrap_or(shell.system);
	theme.apply(doc);
}

/// Takes the system's appearance, shown unless the user pinned a theme.
pub fn follow_system(doc: &mut Document, dark: bool) {
	let body = doc.body();
	let shell = doc.state_mut::<Shell>(body).expect("the shell is mounted");
	shell.system = if dark { Theme::Dark } else { Theme::Light };
	let theme = shell.pinned.unwrap_or(shell.system);
	theme.apply(doc);
}
