//! Moving between views and arranging them.

use std::cell::Cell;

use brayer::{
	icons::Icon,
	kit::{
		Axis, Breadcrumb, Breadcrumbs, BreadcrumbsAction, NavGroup, NavGroupAction, NavRow,
		PageAction, Pager, PagerKind, Split, Tab, Tabs, TabsAction,
	},
	ui::{Document, EventKind, NodeId, Tag, ui},
};

use super::{demo, element, readout};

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

pub fn breadcrumbs(doc: &mut Document, page: NodeId) {
	const PATH: [&str; 6] = ["Home", "Projects", "Brayer", "examples", "gallery", "main.rs"];
	let props = |at: usize, max: usize| {
		let crumbs = PATH[..=at].iter().enumerate().map(|(i, label)| Breadcrumb {
			label:      (*label).to_owned(),
			selectable: i != at,
			current:    i == at,
			arrive:     false,
		});
		Breadcrumbs::<()>::default().label("Path").items(crumbs.collect()).max(max)
	};
	for (title, at, max) in [("Click to go up", 3, 10), ("Folded in the middle", 5, 4)] {
		let stage = demo(doc, page, title);
		let crumbs = doc.mount_component::<Breadcrumbs>(stage, props(at, max));
		doc.on_action::<BreadcrumbsAction>(crumbs, move |doc, BreadcrumbsAction::Select(i)| {
			doc.patch_component::<Breadcrumbs>(crumbs, props(*i, max));
			true
		});
	}
}

pub fn pager(doc: &mut Document, page: NodeId) {
	const LAST: usize = 9;
	const SIZE: u64 = 25;
	/// The page an action leads to, from page `at`.
	fn turn(action: &PageAction, at: usize) -> usize {
		match action {
			PageAction::First => 0,
			PageAction::Previous => at.saturating_sub(1),
			PageAction::Next | PageAction::More => (at + 1).min(LAST),
			PageAction::Last => LAST,
			PageAction::Page(n) => *n,
		}
	}

	let stage = demo(doc, page, "Range");
	let root =
		doc.mount_component::<Pager>(stage, Pager::<()>::default().kind(PagerKind::Range));
	let handle = Pager::handle(doc, root).expect("just mounted");
	let show = move |doc: &mut Document, at: usize| {
		let first = at as u64 * SIZE;
		handle.set_range(doc, first + 1, first + SIZE, (LAST as u64 + 1) * SIZE);
	};
	show(doc, 0);
	let at = Cell::new(0);
	doc.on_action::<PageAction>(root, move |doc, action| {
		at.set(turn(action, at.get()));
		show(doc, at.get());
		true
	});

	for (title, kind) in [("Pages", PagerKind::Pages), ("Dots", PagerKind::Dots)] {
		let stage = demo(doc, page, title);
		let props =
			move |at: usize| Pager::<()>::default().kind(kind).pages((0..=LAST).collect(), at);
		let root = doc.mount_component::<Pager>(stage, props(0));
		let at = Cell::new(0);
		doc.on_action::<PageAction>(root, move |doc, action| {
			at.set(turn(action, at.get()));
			doc.patch_component::<Pager>(root, props(at.get()));
			true
		});
	}
}

pub fn nav(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Groups fold; their counts stay");
	doc.add_class(stage, "narrow");
	/// Label, icon and count.
	type Row = (&'static str, Icon, &'static str);
	let groups: [(&str, &[Row]); 2] = [
		("Library", &[
			("Recent", Icon::Clock, "8"),
			("Starred", Icon::Star, "3"),
			("Archive", Icon::Package, ""),
		]),
		("Team", &[("Members", Icon::Users, "14"), ("Billing", Icon::Cart, "")]),
	];
	for (label, rows) in groups {
		let root = doc.mount_component::<NavGroup>(stage, NavGroup::default().key(label).label(label));
		let group = *doc.component_state::<NavGroup>(root).expect("just mounted");
		group.set_count(doc, rows.len());
		doc.on_action::<NavGroupAction>(root, move |doc, action| {
			if let NavGroupAction::Toggle(collapsed) = action {
				group.set_collapsed(doc, *collapsed);
			}
			true
		});
		for &(label, icon, meta) in rows {
			let row = doc.mount_component::<NavRow>(
				group.items,
				NavRow::default().id(label).icon(icon).label(label).meta(meta),
			);
			doc.on(row, EventKind::Click, move |doc, _| {
				let handle = *doc.component_state::<NavRow>(row).expect("mounted");
				let on = doc.has_class(row, "on");
				handle.set_on(doc, !on);
			});
		}
	}
}

pub fn split(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Drag a divider; double-click resets it");
	doc.add_classes(stage, "tall flush");
	let outer = doc.mount_component::<Split>(
		stage,
		Split::<()>::default().fraction(0.32).min(90.0, 160.0).label("Resize sidebar"),
	);
	let outer = Split::handle(doc, outer).expect("just mounted");
	let inner = doc.mount_component::<Split>(
		outer.second,
		Split::<()>::default()
			.axis(Axis::Column)
			.fraction(0.64)
			.min(60.0, 60.0)
			.label("Resize output"),
	);
	let inner = Split::handle(doc, inner).expect("just mounted");
	for (parent, label) in [(outer.first, "Sidebar"), (inner.first, "Editor"), (inner.second, "Output")] {
		let pane = element(doc, parent, Tag::Div, "pane");
		ui!(retain doc, pane => <span class="dim">{label}</span>);
	}
}
