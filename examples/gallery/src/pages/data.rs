//! Components that show collections and values.

use std::{
	cell::{Cell, RefCell},
	cmp::Ordering,
	collections::HashMap,
	rc::Rc,
};

use brayer::{
	icons::Icon,
	kit::{
		Avatar, AvatarKind, AvatarSize, Badge, Button, Chip, ChipAction, ChipTone, Grid,
		GridEvent, GridHandle, GridModel, JsonAction, JsonTree, Listbox, ListboxAction, ListboxRow,
		Meter, Presence, SearchField, Table, TreeAction, TreeItem, TreePane, card_stack::{self as deck, CardStack},
		grid::{Cell as GridCell, CellKind, GridSource, Header},
		json_tree::JsonTreeProps,
		meter::{MeterLevel, MeterSize},
		table::{Align, Column, SortDirection, TableAction, TableProps, cell, row},
		toast, FieldAction,
	},
	ui::{Document, EventKind, NodeId, Tag, ui},
	window::Json,
};

use super::{demo, element, readout};

/// Name, language, stars and share of a made-up project.
type Project = (String, &'static str, u32, f32);

fn projects() -> Vec<Project> {
	let words = ["amber", "birch", "cedar", "delta", "ember", "fjord", "grove", "harbor"];
	let kinds = ["cli", "ui", "db", "net", "fs"];
	let languages = ["Rust", "Swift", "Kotlin", "TypeScript"];
	(0..1_000_usize)
		.map(|i| {
			let name = format!("{}-{}-{i:03}", words[i % words.len()], kinds[i % kinds.len()]);
			let stars = (i * 7_919 % 48_611) as u32;
			(name, languages[i * 31 % 7 % languages.len()], stars, (i * 613 % 1_000) as f32 / 10.0)
		})
		.collect()
}

const COLUMNS: [Column<'static>; 4] = [
	Column { label: "Project", class: "", width: None, grow: 1.0, align: Align::Start, sortable: true },
	Column { label: "Language", class: "", width: Some(110.0), grow: 0.0, align: Align::Start, sortable: true },
	Column { label: "Stars", class: "", width: Some(80.0), grow: 0.0, align: Align::End, sortable: true },
	Column { label: "Coverage", class: "", width: Some(96.0), grow: 0.0, align: Align::End, sortable: true },
];

const fn table_props(sorted: Option<(usize, SortDirection)>) -> TableProps<'static> {
	TableProps { columns: &COLUMNS, stride: 32.0, row_count: 1_000, sorted, label: "Projects" }
}

pub fn table(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "1,000 rows: click a heading to sort");
	doc.add_classes(stage, "tall flush table");
	let rows = Rc::new(RefCell::new(projects()));
	let root = doc.mount_component::<Table>(stage, table_props(None));
	let table = doc.component_state::<Table>(root).expect("just mounted").clone();
	let columns = Rc::clone(&table.columns);
	let shown = Rc::clone(&rows);
	doc.on_item_demand(table.body, move |doc, list| {
		let (shown, columns) = (&shown, &columns);
		doc.bind_item_rows(list, |doc, i, _, old| {
			let node = old.unwrap_or_else(|| {
				let node = doc.create(Tag::Div);
				doc.add_class(node, "table-row");
				row(doc, node);
				for &column in columns.iter() {
					let slot = element(doc, node, Tag::Div, "table-cell");
					cell(doc, slot, column);
				}
				node
			});
			let (name, language, stars, coverage) = &shown.borrow()[i];
			let texts = [name.clone(), (*language).to_owned(), stars.to_string(), format!("{coverage:.1}%")];
			for (slot, text) in doc.children(node).to_vec().into_iter().zip(texts) {
				doc.set_text(slot, &text);
			}
			node
		});
	});
	doc.on_action::<TableAction>(root, move |doc, action| {
		let TableAction::Sort(column, direction) = *action else {
			return false;
		};
		rows.borrow_mut().sort_by(|a, b| {
			let order = match column {
				0 => a.0.cmp(&b.0),
				1 => a.1.cmp(b.1),
				2 => a.2.cmp(&b.2),
				_ => a.3.partial_cmp(&b.3).unwrap_or(Ordering::Equal),
			};
			if direction == SortDirection::Descending { order.reverse() } else { order }
		});
		doc.patch_component::<Table>(root, table_props(Some((column, direction))));
		doc.refresh_item_demand(table.body);
		true
	});
}

/// A made-up order book of 100,000 rows; only edited cells are stored.
#[derive(Default)]
struct Orders {
	edits: HashMap<(usize, usize), String>,
}

const HEADERS: [&str; 7] = ["id", "customer", "city", "status", "quantity", "price", "note"];

impl GridModel for Orders {
	fn rows(&self) -> usize {
		100_000
	}

	fn columns(&self) -> usize {
		HEADERS.len()
	}

	fn header(&self, col: usize) -> Header<'_> {
		Header::new(HEADERS[col])
	}

	fn cell(&self, row: usize, col: usize) -> GridCell<'_> {
		let customers = ["Ada Lovelace", "Grace Hopper", "Ken Thompson", "Radia Perlman", "Barbara Liskov"];
		let cities = ["Lisbon", "Kyoto", "Montréal", "Nairobi", "Oslo", "Valparaíso"];
		let states = ["paid", "packed", "shipped", "returned"];
		let mix = row.wrapping_mul(2_654_435_761) >> 7;
		let kind = if matches!(col, 0 | 4 | 5) { CellKind::Number } else { CellKind::Plain };
		if let Some(text) = self.edits.get(&(row, col)) {
			return GridCell::new(text.as_str(), kind);
		}
		match col {
			0 => GridCell::new((row + 1).to_string(), kind),
			1 => GridCell::new(customers[mix % customers.len()], kind),
			2 => GridCell::new(cities[mix % cities.len()], kind),
			3 => GridCell::new(states[mix % states.len()], kind),
			4 => GridCell::new((1 + mix % 40).to_string(), kind),
			5 => GridCell::new(format!("{}.{:02}", 5 + mix % 400, mix % 100), kind),
			_ => GridCell::new("", kind),
		}
	}
}

pub fn grid(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "100,000 rows: select a range, double-click to edit");
	doc.add_classes(stage, "tall flush");
	let model = Rc::new(RefCell::new(Orders::default()));
	let source: GridSource = model.clone();
	let root = doc.mount_component::<Grid>(stage, source);
	let grid = GridHandle::from_root(root);
	doc.on_action::<GridEvent>(root, move |doc, event| {
		let GridEvent::Commit { row, col, text } = event else {
			return false;
		};
		model.borrow_mut().edits.insert((*row, *col), text.clone());
		grid.refresh_rows(doc, std::slice::from_ref(&(*row..*row + 1)));
		true
	});
	grid.get_mut(doc).expect("just mounted").set_frozen(1);
	grid.refresh(doc);
	doc.after_layout(root, move |doc| {
		grid.with(doc, |grid, doc, model| grid.fit_all(doc, model));
	});
}

pub fn tree(doc: &mut Document, page: NodeId) {
	let file = |id: &str, icon| TreeItem::new(id, id.rsplit('/').next().unwrap_or(id)).icon(icon);
	let items = vec![
		file("crates", Icon::Folder).open(true).children(vec![
			file("crates/brayer", Icon::Folder).open(true).children(vec![
				file("crates/brayer/lib.rs", Icon::FileCode).badge("2"),
				file("crates/brayer/Cargo.toml", Icon::File),
			]),
		]),
		file("examples", Icon::Folder).meta("2").children(vec![
			file("examples/gallery", Icon::Folder),
			file("examples/hello", Icon::Folder),
		]),
		file("LICENSE", Icon::File),
		file("README.md", Icon::Markdown),
	];
	let stage = demo(doc, page, "Files, with a filter");
	doc.add_class(stage, "tall");
	let tree = brayer::kit::Tree::default().label("Files").items(items).selected("README.md");
	let pane = doc.mount_component::<TreePane>(
		stage,
		TreePane::default().placeholder("Filter files").tree(tree),
	);
	let out = readout(doc, stage, "README.md");
	doc.on_action::<TreeAction>(pane, move |doc, action| {
		if let TreeAction::Select(id) | TreeAction::Activate(id) = action {
			doc.set_text(out, id);
		}
		true
	});
}

pub fn json(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Click to fold; each row copies its value or path");
	let value: Json = r#"{
		"name": "gallery",
		"platforms": ["macos", "windows", "linux", "web", "ios", "android"],
		"window": { "width": 1440, "height": 900, "resizable": true },
		"parent": null,
		"pi": 3.14159
	}"#
	.parse()
	.expect("valid JSON");
	let tree = doc.mount_component::<JsonTree>(
		stage,
		JsonTreeProps { label: "App manifest", value: &value },
	);
	doc.on_action::<JsonAction>(tree, |doc, action| {
		let JsonAction::Copy(text) = action else {
			return false;
		};
		doc.copy(text.clone());
		toast(doc, "Copied", text);
		true
	});
}

pub fn listbox(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Type to search, ↑ ↓ to move, ⏎ to choose");
	doc.add_class(stage, "narrow");
	let entry = |group: &str, icon: Icon, label: &str, detail: &str| ListboxRow {
		group: group.to_owned(),
		icon: Some(icon.to_any()),
		label: label.to_owned(),
		detail: detail.to_owned(),
		..ListboxRow::default()
	};
	let entries = vec![
		entry("Files", Icon::FilePlus, "New file", "Create an empty file"),
		entry("Files", Icon::FolderOpen, "Open folder", "Show another project"),
		entry("Files", Icon::Save, "Save all", "Write every change"),
		entry("View", Icon::Sidebar, "Toggle sidebar", "Hide or show it"),
		entry("View", Icon::ZoomIn, "Zoom in", "Make everything larger"),
		entry("Help", Icon::Keyboard, "Shortcuts", "List every shortcut"),
	];
	let labels: Vec<String> = entries.iter().map(|row| row.label.clone()).collect();
	let search = doc.mount_component::<SearchField>(
		stage,
		SearchField::<()>::default().label("Search commands").placeholder("Search commands"),
	);
	let input = doc.component_state::<SearchField>(search).expect("just mounted").field().input;
	let list = doc.mount_component::<Listbox>(stage, Listbox::new(entries).input(input));
	let handle = *doc.component_state::<Listbox>(list).expect("just mounted");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<FieldAction>(search, move |doc, action| {
		if let FieldAction::Input(query) = action {
			handle.filter(doc, query);
		}
		true
	});
	doc.on_action::<ListboxAction>(list, move |doc, action| {
		if let ListboxAction::Activate(i, _) = action {
			doc.set_text(out, &labels[*i]);
		}
		true
	});
}

pub fn avatar(doc: &mut Document, page: NodeId) {
	let people = [("AL", "Ada Lovelace"), ("GH", "Grace Hopper"), ("KT", "Ken Thompson")];
	let stage = demo(doc, page, "Presence");
	for ((initials, name), presence) in
		people.into_iter().zip([Presence::Live, Presence::Idle, Presence::Done])
	{
		doc.mount_component::<Avatar>(
			stage,
			Avatar::new(initials).seed(name).title(name).size(AvatarSize::Lg).presence(presence),
		);
	}
	let stage = demo(doc, page, "Sizes");
	for size in [AvatarSize::Xs, AvatarSize::Sm, AvatarSize::Md, AvatarSize::Lg] {
		doc.mount_component::<Avatar>(stage, Avatar::new("AL").seed("Ada Lovelace").size(size));
	}
	let stage = demo(doc, page, "Kinds");
	for kind in [AvatarKind::Account, AvatarKind::Workspace] {
		doc.mount_component::<Avatar>(
			stage,
			Avatar::new("B").seed("Brayer").kind(kind).size(AvatarSize::Lg).label("Brayer"),
		);
	}
	doc.mount_component::<Avatar>(
		stage,
		Avatar::new("B")
			.seed("Brayer")
			.kind(AvatarKind::Disc)
			.size(AvatarSize::Lg)
			.label("Brayer")
			.class("disc"),
	);
}

pub fn badge(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Badges");
	for text in ["3", "99+", "New"] {
		doc.mount_component::<Badge>(stage, text);
	}
	let stage = demo(doc, page, "Chip tones");
	for (label, tone) in [
		("Neutral", ChipTone::Neutral),
		("Accent", ChipTone::Accent),
		("Success", ChipTone::Success),
		("Warning", ChipTone::Warning),
		("Danger", ChipTone::Danger),
	] {
		doc.mount_component::<Chip>(stage, Chip::default().label(label).tone(tone));
	}
	let stage = demo(doc, page, "Dismissable");
	for label in ["rust", "gpu", "css"] {
		let chip = doc.mount_component::<Chip>(
			stage,
			Chip::default().label(label).icon(Icon::Tag).dismissable(format!("Remove {label}")),
		);
		doc.on_action::<ChipAction>(chip, move |doc, ChipAction::Dismiss| {
			doc.remove(chip);
			true
		});
	}
}

pub fn meter(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Levels");
	for (label, value, level) in [
		("Memory", 0.42, None),
		("Disk", 0.78, Some(MeterLevel::Warn)),
		("CPU", 0.96, Some(MeterLevel::Bad)),
	] {
		let line = element(doc, stage, Tag::Div, "meter-line");
		ui!(retain doc, line => <span>{label}</span>);
		let mut meter = Meter::new(label, value).size(MeterSize::Large);
		if let Some(level) = level {
			meter = meter.level(level);
		}
		doc.mount_component::<Meter>(line, meter);
		ui!(retain doc, line => <span class="dim">{format!("{:.0}%", value * 100.0)}</span>);
	}
	let stage = demo(doc, page, "Animated");
	let line = element(doc, stage, Tag::Div, "meter-line");
	let root = doc.mount_component::<Meter>(line, Meter::new("Upload", 0.1).size(MeterSize::Large));
	let handle = *doc.component_state::<Meter>(root).expect("just mounted");
	let more = doc.mount_component::<Button>(stage, Button::default().label("Add 20%"));
	let value = Cell::new(0.1);
	doc.on(more, EventKind::Click, move |doc, _| {
		value.set(if value.get() > 0.95 { 0.1 } else { f64::min(value.get() + 0.2, 1.0) });
		handle.set_value(doc, value.get());
	});
}

pub fn card_stack(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Click a card behind to bring it forward");
	doc.add_class(stage, "deck");
	let root = doc.mount_component::<CardStack>(stage, CardStack::default().front(2));
	let cards: Vec<NodeId> = ["Draft", "Review", "Approve", "Release", "Announce"]
		.into_iter()
		.enumerate()
		.map(|(i, title)| {
			let card = element(doc, root, Tag::Div, "kit-stack-card deck-card");
			ui!(retain doc, card => <span class="dim">{format!("Step {}", i + 1)}</span>);
			ui!(retain doc, card => <strong>{title}</strong>);
			card
		})
		.collect();
	deck::arrange(doc, root, &cards, 2);
	doc.on(root, EventKind::Click, move |doc, ev| {
		if let Some(i) = deck::card_at(doc, root, ev.target) {
			deck::arrange(doc, root, &cards, i);
		}
	});
}
