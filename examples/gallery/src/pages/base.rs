//! The unstyled components, with a look written here in `base.css`.

use brayer::{
	base::{
		Accordion, Align, Avatar, Button, Calendar, CalendarChange, Checkbox, CheckboxChange,
		Checked, Collapsible, CollapsiblePanel, CollapsibleTrigger, Color, ColorPicker,
		ColorPickerChange, Combobox, ComboboxChange, Date, DatePicker, DatePickerChange, Dialog,
		DialogKind, Editor, EditorChange, GridArea, GridLayout, GridLayoutChange, HoverCard, Input,
		InputChange, Link, LinkOpen, NavStack, NavStackChange, NumberInput, NumberInputChange,
		OtpInput, OtpInputChange, Pagination, PaginationChange, Popover, PopoverChange, Popup,
		PopupDismiss, Progress, Radio, RadioGroup, RadioGroupChange, Resizable, ResizableChange,
		ResizablePanel, Select, SelectChange, SelectOption, Slider, SliderChange, Switch,
		SwitchChange, Tab, TabList, TabPanel, Table, TableColumn, TableSort, TableSortChange, Tabs,
		Time, TimeField, TimeFieldChange, Toast, ToastAction, Toasts, Toggle, ToggleChange,
		ToggleGroup, ToggleGroupChange, Tooltip, Tree, TreeChange, TreeItem, code::Diagnostic,
	},
	icons::{Icon, IconHandle},
	ui::{Document, EventKind, NodeId, Tag, placement::Side},
};

use super::{demo, element, readout};

/// Mounts a button that reads `text`.
fn text_button(doc: &mut Document, parent: NodeId, props: Button, text: &str) -> NodeId {
	let button = doc.mount_component::<Button>(parent, props);
	doc.add_class(button, "b-button");
	doc.append_text(button, text);
	button
}

pub fn button(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "No look of its own");
	let bare = doc.mount_component::<Button>(stage, Button::default());
	doc.append_text(bare, "Plain text until the app styles it");

	let stage = demo(doc, page, "Styled by the app");
	text_button(doc, stage, Button::default(), "Button");
	text_button(doc, stage, Button::default().disabled(true), "Disabled");
}

/// Mounts a checkbox with the app's check mark and `text`.
fn text_checkbox(doc: &mut Document, parent: NodeId, props: Checkbox, text: &str) -> NodeId {
	let root = doc.mount_component::<Checkbox>(parent, props);
	doc.add_class(root, "b-check");
	let indicator = doc.children(root)[0];
	IconHandle::mount(Icon::Check, doc, indicator);
	doc.append_text(root, text);
	root
}

pub fn checkbox(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keeps its own state");
	let updates =
		text_checkbox(doc, stage, Checkbox::default().default_checked(true), "Product updates");
	let out = readout(doc, stage, "Subscribed");
	doc.on_action::<CheckboxChange>(updates, move |doc, change| {
		doc.set_text(
			out,
			if change.checked {
				"Subscribed"
			} else {
				"Not subscribed"
			},
		);
		true
	});

	let stage = demo(doc, page, "Mixed: stands for the two below");
	let all = text_checkbox(doc, stage, Checkbox::default().checked(Checked::Mixed), "All files");
	let files = [("notes.md", true), ("draft.md", false)]
		.map(|(name, on)| text_checkbox(doc, stage, Checkbox::default().default_checked(on), name));
	for file in files {
		doc.on_action::<CheckboxChange>(file, move |doc, _| {
			let on = files.map(|file| Checkbox::checked_of(doc, file) == Checked::On);
			let checked = match on {
				[true, true] => Checked::On,
				[false, false] => Checked::Off,
				_ => Checked::Mixed,
			};
			doc.patch_component::<Checkbox>(all, Checkbox::default().checked(checked));
			true
		});
	}
	doc.on_action::<CheckboxChange>(all, move |doc, change| {
		doc.patch_component::<Checkbox>(all, Checkbox::default().checked(change.checked));
		for file in files {
			// Given once, it stays the file's own state after the second patch.
			doc.patch_component::<Checkbox>(file, Checkbox::default().checked(change.checked));
			doc.patch_component::<Checkbox>(file, Checkbox::default());
		}
		true
	});

	let stage = demo(doc, page, "Disabled");
	text_checkbox(doc, stage, Checkbox::default().disabled(true), "Not available");
}

pub fn radio(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Arrow keys choose");
	let group = doc.mount_component::<RadioGroup>(
		stage,
		RadioGroup::default()
			.default_value("standard")
			.label("Delivery"),
	);
	doc.add_class(group, "b-radios");
	for (value, text, disabled) in [
		("standard", "Standard, 3 to 5 days", false),
		("express", "Express, tomorrow", false),
		("pickup", "Pickup, not available", true),
	] {
		let radio =
			doc.mount_component::<Radio>(group, Radio::default().value(value).disabled(disabled));
		doc.add_class(radio, "b-radio");
		doc.append_text(radio, text);
	}
	let out = readout(doc, stage, "standard");
	doc.on_action::<RadioGroupChange>(group, move |doc, change| {
		doc.set_text(out, &change.value);
		true
	});
}

pub fn toggle(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Alone");
	let mute = doc.mount_component::<Toggle>(stage, Toggle::default());
	doc.add_class(mute, "b-button");
	doc.append_text(mute, "Mute");
	let out = readout(doc, stage, "Sound is on");
	doc.on_action::<ToggleChange>(mute, move |doc, change| {
		doc.set_text(
			out,
			if change.pressed {
				"Sound is off"
			} else {
				"Sound is on"
			},
		);
		true
	});

	let stage = demo(doc, page, "Disabled");
	let off = doc.mount_component::<Toggle>(stage, Toggle::default().disabled(true));
	doc.add_class(off, "b-button");
	doc.append_text(off, "Mute");
}

pub fn toggle_group(doc: &mut Document, page: NodeId) {
	for (title, multiple, on, names) in [
		("One on", false, "Left", ["Left", "Center", "Right"]),
		("Any number on", true, "Bold", ["Bold", "Italic", "Underline"]),
	] {
		let stage = demo(doc, page, title);
		let group = doc.mount_component::<ToggleGroup>(
			stage,
			ToggleGroup::default()
				.multiple(multiple)
				.default_value(vec![on.to_owned()])
				.label(title),
		);
		doc.add_class(group, "b-toggles");
		for name in names {
			let toggle = doc.mount_component::<Toggle>(group, Toggle::default().value(name));
			doc.add_class(toggle, "b-button");
			doc.append_text(toggle, name);
		}
		let out = readout(doc, stage, on);
		doc.on_action::<ToggleGroupChange>(group, move |doc, change| {
			let on = change.value.join(", ");
			doc.set_text(out, if on.is_empty() { "None" } else { &on });
			true
		});
	}
}

/// Mounts a collapsible with the app's arrow, a heading and a line of text.
fn section(doc: &mut Document, parent: NodeId, props: Collapsible, title: &str, text: &str) {
	let root = doc.mount_component::<Collapsible>(parent, props);
	doc.add_class(root, "b-section");
	let trigger = doc.mount_component::<CollapsibleTrigger>(root, CollapsibleTrigger::default());
	doc.append_text(trigger, title);
	let arrow = IconHandle::mount(Icon::Chev, doc, trigger).root;
	doc.set_attr(arrow, "aria-hidden", "true");
	let panel = doc.mount_component::<CollapsiblePanel>(root, CollapsiblePanel::default());
	doc.append_text(panel, text);
}

pub fn collapsible(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keeps its own state");
	section(
		doc,
		stage,
		Collapsible::default().default_open(true),
		"Release notes",
		"The panel stays mounted while closed and keeps what it holds.",
	);

	let stage = demo(doc, page, "Disabled");
	section(doc, stage, Collapsible::default().disabled(true), "Archived", "Nothing to see.");
}

pub fn accordion(doc: &mut Document, page: NodeId) {
	for (title, multiple) in [("One open at a time", false), ("Any number open", true)] {
		let stage = demo(doc, page, title);
		let accordion = doc.mount_component::<Accordion>(
			stage,
			Accordion::default()
				.multiple(multiple)
				.default_value(vec!["ship".to_owned()]),
		);
		doc.add_class(accordion, "b-accordion");
		for (value, question, answer) in [
			("ship", "When does it ship?", "Orders leave the next working day."),
			("return", "Can I return it?", "Within 30 days, unused."),
			("repair", "Who repairs it?", "Any of our workshops."),
		] {
			section(doc, accordion, Collapsible::default().value(value), question, answer);
		}
	}
}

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

pub fn pagination(doc: &mut Document, page: NodeId) {
	for (title, count, siblings) in [("Nine pages", 9, 1), ("More around the current one", 40, 2)] {
		let stage = demo(doc, page, title);
		let pages = doc.mount_component::<Pagination>(
			stage,
			Pagination::default()
				.count(count)
				.siblings(siblings)
				.default_page(5),
		);
		doc.add_class(pages, "b-pages");
		let out = readout(doc, stage, "Page 5");
		doc.on_action::<PaginationChange>(pages, move |doc, change| {
			doc.set_text(out, &format!("Page {}", change.page));
			true
		});
	}
}

pub fn link(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "The app decides what opens");
	for (href, text, disabled) in [
		("app:settings", "Settings", false),
		("https://github.com/zerx-lab/brayer", "Source code", false),
		("app:admin", "Not allowed", true),
	] {
		let link = doc.mount_component::<Link>(stage, Link::default().href(href).disabled(disabled));
		doc.add_class(link, "b-link");
		doc.append_text(link, text);
	}
	let out = readout(doc, stage, "Nothing followed yet");
	doc.on_action::<LinkOpen>(stage, move |doc, open| {
		doc.set_text(out, &format!("Would open {}", open.href));
		true
	});
}

pub fn switch(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Keeps its own state");
	let wifi =
		doc.mount_component::<Switch>(stage, Switch::default().default_checked(true).label("Wi-Fi"));
	let out = readout(doc, stage, "Wi-Fi is on");
	doc.on_action::<SwitchChange>(wifi, move |doc, change| {
		doc.set_text(
			out,
			if change.checked {
				"Wi-Fi is on"
			} else {
				"Wi-Fi is off"
			},
		);
		true
	});

	let stage = demo(doc, page, "Controlled: the app refuses to turn it off");
	let locked = doc
		.mount_component::<Switch>(stage, Switch::default().checked(true).label("Required setting"));
	let out = readout(doc, stage, "On");
	doc.on_action::<SwitchChange>(locked, move |doc, _| {
		doc.set_text(out, "An administrator keeps this on");
		true
	});

	let stage = demo(doc, page, "Disabled");
	let off = doc.mount_component::<Switch>(
		stage,
		Switch::default()
			.disabled(true)
			.label("Unavailable setting"),
	);
	for node in [wifi, locked, off] {
		doc.add_class(node, "b-switch");
	}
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

pub fn dialog(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Closed by Escape or a press outside");
	let text = ["Share", "Share this board", "Anyone with the link can view it."];
	asks(doc, stage, DialogKind::Dialog, text, &["Copy link", "Done"]);
}

pub fn alert_dialog(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "A press outside does not close it");
	let text = ["Delete", "Delete this board?", "This cannot be undone."];
	asks(doc, stage, DialogKind::Alert, text, &["Cancel", "Delete"]);
}

pub fn sheet(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Stands on an edge of the window");
	for (side, name) in [(Side::Left, "Left"), (Side::Right, "Right"), (Side::Below, "Bottom")] {
		let text = [name, "Filters", "Narrow down what the board shows."];
		asks(doc, stage, DialogKind::Sheet(side), text, &["Done"]);
	}
}

pub fn input(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "One line");
	let props = Input::default().label("Name").placeholder("Name");
	let name = doc.mount_component::<Input>(stage, props);
	doc.add_class(name, "b-field");
	let out = readout(doc, stage, "Type, then press Enter");
	doc.on_action::<InputChange>(name, move |doc, change| {
		let verb = if change.submit { "Sent" } else { "Typing" };
		doc.set_text(out, &format!("{verb}: {}", change.value));
		true
	});

	let stage = demo(doc, page, "Marked as wrong");
	let props = Input::default()
		.label("Email")
		.default_value("not an address");
	let email = doc.mount_component::<Input>(stage, props.invalid(true));
	doc.add_class(email, "b-field");
}

pub fn textarea(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Enter starts a new line");
	let props = Input::default()
		.label("Note")
		.placeholder("Note")
		.multiline(true);
	let note = doc.mount_component::<Input>(stage, props);
	doc.add_class(note, "b-field");
	let out = readout(doc, stage, "0 characters");
	doc.on_action::<InputChange>(note, move |doc, change| {
		doc.set_text(out, &format!("{} characters", change.value.chars().count()));
		true
	});

	let stage = demo(doc, page, "Disabled");
	let props = Input::default()
		.label("Archived note")
		.default_value("Archived notes\ncannot be edited.")
		.multiline(true);
	let archived = doc.mount_component::<Input>(stage, props.disabled(true));
	doc.add_class(archived, "b-field");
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
";

const JSON: &str = r#"{
  "name": "brayer",
  "description": "Native UI for Rust: a retained DOM, CSS and a GPU renderer, without a web view.",
  "features": ["editor"]
}
"#;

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

pub fn number_input(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "From 1 to 20");
	let guests = doc.mount_component::<NumberInput>(
		stage,
		NumberInput::default()
			.label("Guests")
			.default_value(2.0)
			.min(1.0)
			.max(20.0),
	);
	doc.add_class(guests, "b-number");
	let parts = doc.children(guests).to_vec();
	doc.append_text(parts[0], "−");
	doc.append_text(parts[2], "+");
	let out = readout(doc, stage, "2 guests");
	doc.on_action::<NumberInputChange>(guests, move |doc, change| {
		doc.set_text(out, &format!("{} guests", change.value));
		true
	});
}

pub fn otp_input(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Takes digits, typed or pasted");
	let code = doc.mount_component::<OtpInput>(stage, OtpInput::default().label("Code"));
	doc.add_class(code, "b-code");
	let out = readout(doc, stage, "Six digits");
	doc.on_action::<OtpInputChange>(code, move |doc, change| {
		doc.set_text(
			out,
			if change.complete {
				"Complete"
			} else {
				"Six digits"
			},
		);
		true
	});
}

pub fn slider(doc: &mut Document, page: NodeId) {
	for (title, max, step, value) in [("By one", 100.0, 1.0, 40.0), ("By a quarter", 2.0, 0.25, 1.0)]
	{
		let stage = demo(doc, page, title);
		let slider = doc.mount_component::<Slider>(
			stage,
			Slider::default()
				.label(title)
				.max(max)
				.step(step)
				.default_value(value),
		);
		doc.add_class(slider, "b-slider");
		let out = readout(doc, stage, &value.to_string());
		doc.on_action::<SliderChange>(slider, move |doc, change| {
			doc.set_text(out, &change.value.to_string());
			true
		});
	}
}

pub fn popover(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Focus moves in, and back on Escape");
	let trigger = text_button(doc, stage, Button::default(), "Rename");
	let surface = doc.mount_component::<Popover>(
		stage,
		Popover::default().trigger(trigger).gap(6.0).label("Rename"),
	);
	doc.add_class(surface, "b-surface");
	let field = element(doc, surface, Tag::Input, "b-field");
	doc.set_attr(field, "aria-label", "Name");
	doc.set_attr(field, "placeholder", "Name");
	let done = text_button(doc, surface, Button::default(), "Done");
	doc.on(done, EventKind::Click, move |doc, _| Popover::set_open(doc, surface, false));
	let out = readout(doc, stage, "Closed");
	doc.on_action::<PopoverChange>(surface, move |doc, change| {
		doc.set_text(out, if change.open { "Open" } else { "Closed" });
		true
	});

	let stage = demo(doc, page, "Sides, centered on the trigger");
	stage_sides(doc, stage);
}

pub fn popup(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "The app opens and closes it");
	let button = text_button(doc, stage, Button::default(), "Details");
	let details = move |open| Popup::default().anchor(button).gap(6.0).open(open);
	let popup = doc.mount_component::<Popup>(stage, details(false));
	doc.add_class(popup, "b-surface");
	doc.append_text(popup, "Focus stays on the button");
	let out = readout(doc, stage, "Closed");
	doc.on(button, EventKind::Click, move |doc, _| {
		let open = !Popup::is_open(doc, popup);
		doc.patch_component::<Popup>(popup, details(open));
		doc.set_text(out, if open { "Open" } else { "Closed by the button" });
	});
	doc.on_action::<PopupDismiss>(popup, move |doc, asked| {
		doc.patch_component::<Popup>(popup, details(false));
		doc.set_text(
			out,
			if asked.outside {
				"Closed by a press outside"
			} else {
				"Closed by Escape"
			},
		);
		true
	});

	let stage = demo(doc, page, "Beside a field while it has focus");
	let props = Input::default().label("Password").placeholder("Password");
	let field = doc.mount_component::<Input>(stage, props);
	doc.add_class(field, "b-field");
	let hint = move |open| {
		Popup::default()
			.anchor(field)
			.side(Side::Right)
			.gap(6.0)
			.open(open)
	};
	let popup = doc.mount_component::<Popup>(stage, hint(false));
	doc.add_class(popup, "b-surface");
	doc.append_text(popup, "At least 12 characters");
	for (event, open) in [(EventKind::Focus, true), (EventKind::Blur, false)] {
		doc.on(field, event, move |doc, _| {
			doc.patch_component::<Popup>(popup, hint(open));
		});
	}
	doc.on_action::<PopupDismiss>(popup, move |doc, _| {
		doc.patch_component::<Popup>(popup, hint(false));
		true
	});
}

pub fn tooltip(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Waits once, then follows the pointer along");
	for (name, about) in [
		("Cut", "Moves the selection to the clipboard"),
		("Copy", "Copies the selection"),
		("Paste", "Inserts what was copied last"),
	] {
		let trigger = text_button(doc, stage, Button::default(), name);
		let tip = doc.mount_component::<Tooltip>(stage, Tooltip::default().trigger(trigger));
		doc.add_class(tip, "b-tip");
		doc.append_text(tip, about);
	}
}

pub fn hover_card(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "The pointer can move onto it");
	let link = doc.mount_component::<Link>(stage, Link::default().href("app:brayer"));
	doc.add_class(link, "b-link");
	doc.append_text(link, "@brayer");
	let card = doc.mount_component::<HoverCard>(stage, HoverCard::default().trigger(link));
	doc.add_class(card, "b-surface");
	doc.append_text(card, "Native interfaces in Rust, written with DOM and CSS.");
}

pub fn progress(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Moves with its value");
	let bar = doc.mount_component::<Progress>(stage, Progress::default().value(40.0).label("Copy"));
	doc.add_class(bar, "b-progress");
	for (name, value) in [("0%", 0.0), ("40%", 40.0), ("100%", 100.0)] {
		let button = text_button(doc, stage, Button::default(), name);
		doc.on(button, EventKind::Click, move |doc, _| {
			doc.patch_component::<Progress>(bar, Progress::default().value(value).label("Copy"));
		});
	}

	let stage = demo(doc, page, "Not known yet");
	let bar = doc.mount_component::<Progress>(stage, Progress::default().label("Connecting"));
	doc.add_class(bar, "b-progress");
}

fn stage_sides(doc: &mut Document, stage: NodeId) {
	for (side, name) in
		[(Side::Above, "Above"), (Side::Below, "Below"), (Side::Left, "Left"), (Side::Right, "Right")]
	{
		let trigger = text_button(doc, stage, Button::default(), name);
		let props = Popover::default()
			.trigger(trigger)
			.side(side)
			.align(Align::Center);
		let surface = doc.mount_component::<Popover>(stage, props.gap(6.0).label(name));
		doc.add_class(surface, "b-surface");
		doc.append_text(surface, "Flips when there is no room");
	}
}

/// Mounts a select with the app's arrow in its trigger.
fn styled_select(doc: &mut Document, parent: NodeId, props: Select) -> NodeId {
	let root = doc.mount_component::<Select>(parent, props);
	doc.add_class(root, "b-select");
	let trigger = doc.children(root)[0];
	let arrow = IconHandle::mount(Icon::Chev, doc, trigger).root;
	doc.set_attr(arrow, "aria-hidden", "true");
	root
}

pub fn combobox(doc: &mut Document, page: NodeId) {
	let cities = [
		"Amsterdam",
		"Barcelona",
		"Berlin",
		"Copenhagen",
		"Dublin",
		"Helsinki",
		"Lisbon",
		"London",
		"Madrid",
		"Oslo",
		"Paris",
		"Prague",
		"Rome",
		"Stockholm",
		"Vienna",
		"Zurich",
	];
	let stage = demo(doc, page, "Type to find a city");
	let options = cities
		.map(|city| SelectOption::new(city.to_lowercase(), city).disabled(city == "Oslo"))
		.to_vec();
	let city = doc.mount_component::<Combobox>(
		stage,
		Combobox::default()
			.options(options)
			.label("City")
			.placeholder("City")
			.empty("No such city"),
	);
	doc.add_class(city, "b-combobox");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<ComboboxChange>(city, move |doc, change| {
		if change.value.is_empty() {
			doc.set_text(out, "Nothing chosen");
		} else {
			doc.set_text(out, &format!("Chose {}", change.value));
		}
		true
	});
}

pub fn avatar(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Initials until there is a picture");
	for props in [
		Avatar::default().name("Grace Hopper"),
		Avatar::default().name("Ada Lovelace"),
		Avatar::default().name("Three more people").fallback("+3"),
	] {
		let avatar = doc.mount_component::<Avatar>(stage, props);
		doc.add_class(avatar, "b-avatar");
	}
}

/// The files the table lists: name and size in KB.
const FILES: [(&str, u32); 4] =
	[("notes.md", 4), ("budget.csv", 120), ("cover.png", 860), ("draft.md", 12)];

fn file_rows(doc: &mut Document, body: NodeId, by_size: bool, descending: bool) {
	for row in doc.children(body).to_vec() {
		doc.remove(row);
	}
	let mut files = FILES;
	files.sort_by(|a, b| {
		let order = if by_size { a.1.cmp(&b.1) } else { a.0.cmp(b.0) };
		if descending { order.reverse() } else { order }
	});
	for (name, size) in files {
		let row = doc.create(Tag::Tr);
		for text in [name, &format!("{size} KB")] {
			let cell = doc.create(Tag::Td);
			doc.append_text(cell, text);
			doc.append(row, cell);
		}
		doc.append(body, row);
	}
}

pub fn table(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Press a header to sort");
	let files = doc.mount_component::<Table>(
		stage,
		Table::default()
			.label("Files")
			.columns(vec![
				TableColumn::new("name", "Name").sortable(),
				TableColumn::new("size", "Size").sortable(),
			])
			.default_sort(TableSort { key: "name".to_owned(), descending: false }),
	);
	doc.add_class(files, "b-table");
	let body = Table::body(doc, files).expect("just mounted");
	file_rows(doc, body, false, false);
	doc.on_action::<TableSortChange>(files, move |doc, change| {
		file_rows(doc, body, change.sort.key == "size", change.sort.descending);
		true
	});
}

pub fn toast(doc: &mut Document, page: NodeId) {
	let toasts = doc.mount_component::<Toasts>(page, Toasts::default());
	doc.add_class(toasts, "b-toasts");

	let stage = demo(doc, page, "Leaves by itself, not under the pointer");
	let save = text_button(doc, stage, Button::default(), "Save");
	doc.on(save, EventKind::Click, move |doc, _| {
		let toast = Toast::default()
			.title("Saved")
			.text("Your changes are up to date.");
		Toasts::push(doc, toasts, toast);
	});

	let stage = demo(doc, page, "With an action");
	let delete = text_button(doc, stage, Button::default(), "Delete");
	let out = readout(doc, stage, "notes.md is here");
	doc.on(delete, EventKind::Click, move |doc, _| {
		doc.set_text(out, "notes.md is deleted");
		let toast = Toast::default().title("Deleted notes.md").action("Undo");
		Toasts::push(doc, toasts, toast);
	});
	doc.on_action::<ToastAction>(toasts, move |doc, _| {
		doc.set_text(out, "notes.md is here");
		true
	});

	let stage = demo(doc, page, "Stays until closed, read out at once");
	let fail = text_button(doc, stage, Button::default(), "Fail");
	doc.on(fail, EventKind::Click, move |doc, _| {
		let toast = Toast::default()
			.title("Could not save")
			.text("The disk is full.");
		Toasts::push(doc, toasts, toast.urgent(true).timeout(0.0));
	});
}

/// The day the demos take for today: pictures of them must not change.
const TODAY: Option<Date> = Date::new(2026, 8, 12);

fn demo_calendar() -> Calendar {
	let calendar = Calendar::default().label("Day");
	match TODAY {
		Some(today) => calendar.today(today),
		None => calendar,
	}
}

pub fn calendar(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Any day");
	let any = doc.mount_component::<Calendar>(stage, demo_calendar());
	doc.add_class(any, "b-calendar");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<CalendarChange>(any, move |doc, change| {
		doc.set_text(out, &change.value.to_string());
		true
	});

	let stage = demo(doc, page, "No weekends, weeks from Sunday");
	let work = doc.mount_component::<Calendar>(
		stage,
		demo_calendar()
			.week_start(6)
			.blocked(|day| day.weekday() >= 5),
	);
	doc.add_class(work, "b-calendar");
}

pub fn date_picker(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Opens on the chosen day");
	let picker = doc.mount_component::<DatePicker>(
		stage,
		DatePicker::default()
			.calendar(demo_calendar())
			.placeholder("Pick a day"),
	);
	doc.add_class(picker, "b-date");
	IconHandle::mount(Icon::Chev, doc, doc.children(picker)[0]);
	let popup = doc.children(picker)[1];
	doc.add_class(popup, "b-surface");
	doc.add_class(doc.children(popup)[0], "b-calendar");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<DatePickerChange>(picker, move |doc, change| {
		doc.set_text(out, &format!("Chose {}", change.value));
		true
	});
}

pub fn time_field(doc: &mut Document, page: NodeId) {
	let start = Time::new(9, 30, 0).unwrap_or_default();
	for (title, props) in [
		("24 hours", TimeField::default()),
		("12 hours, with seconds", TimeField::default().twelve_hour(true).seconds(true)),
	] {
		let stage = demo(doc, page, title);
		let field = doc.mount_component::<TimeField>(stage, props.label(title).default_value(start));
		doc.add_class(field, "b-time");
		let out = readout(doc, stage, &start.to_string());
		doc.on_action::<TimeFieldChange>(field, move |doc, change| {
			doc.set_text(out, &change.value.to_string());
			true
		});
	}
}

pub fn color_picker(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Area, hue, code and swatches");
	let blue = Color { r: 0x33, g: 0x66, b: 0xff };
	let swatches = [0xe5_484d, 0xf7_6b15, 0x30_a46c, 0x33_66ff, 0x8e_4ec6, 0x1c_2024]
		.map(|rgb: u32| Color { r: (rgb >> 16) as u8, g: (rgb >> 8) as u8, b: rgb as u8 })
		.to_vec();
	let picker = doc.mount_component::<ColorPicker>(
		stage,
		ColorPicker::default()
			.label("Accent")
			.default_value(blue)
			.swatches(swatches),
	);
	doc.add_class(picker, "b-color");
	let popup = doc.children(picker)[1];
	doc.add_class(popup, "b-surface");
	let out = readout(doc, stage, &blue.to_string());
	doc.on_action::<ColorPickerChange>(picker, move |doc, change| {
		doc.set_text(out, &change.value.to_string());
		true
	});
}

pub fn tree(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Arrow keys open, close and move");
	let items = vec![
		TreeItem::new("src", "src").children(vec![
			TreeItem::new("components", "components")
				.children(vec![TreeItem::new("button", "button.rs"), TreeItem::new("tree", "tree.rs")]),
			TreeItem::new("lib", "lib.rs"),
		]),
		TreeItem::new("styles", "styles").children(vec![TreeItem::new("css", "button.css")]),
		TreeItem::new("cargo", "Cargo.toml"),
	];
	let files = doc.mount_component::<Tree>(
		stage,
		Tree::default()
			.items(items)
			.label("Files")
			.default_value("tree")
			.default_expanded(vec!["src".to_owned(), "components".to_owned()]),
	);
	doc.add_class(files, "b-tree");
	let out = readout(doc, stage, "Chose tree");
	doc.on_action::<TreeChange>(files, move |doc, change| {
		if let TreeChange::Select { value, .. } = change {
			doc.set_text(out, &format!("Chose {value}"));
		}
		true
	});
}

pub fn resizable(doc: &mut Document, page: NodeId) {
	for (title, vertical, names) in [
		("Side by side", false, &["Files", "Editor", "Outline"][..]),
		("One above the other", true, &["Editor", "Terminal"][..]),
	] {
		let stage = demo(doc, page, title);
		let panels = (0..names.len())
			.map(|i| ResizablePanel::new(if i == 1 { 2.0 } else { 1.0 }).min(48.0))
			.collect();
		let split = doc.mount_component::<Resizable>(
			stage,
			Resizable::default().panels(panels).vertical(vertical),
		);
		doc.add_class(split, "b-split");
		for (i, name) in names.iter().enumerate() {
			if let Some(panel) = Resizable::panel(doc, split, i) {
				doc.append_text(panel, name);
			}
		}
		let out = readout(doc, stage, "Drag a handle");
		doc.on_action::<ResizableChange>(split, move |doc, change| {
			let total: f32 = change.sizes.iter().sum();
			let parts: Vec<_> = change
				.sizes
				.iter()
				.map(|size| format!("{:.0}%", size / total * 100.0))
				.collect();
			doc.set_text(out, &parts.join(" · "));
			true
		});
	}
}

pub fn grid_layout(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Drag a tile, or its corner");
	let areas = vec![
		GridArea::new("Revenue", (0, 0), (3, 2)).min_span(2, 1),
		GridArea::new("Orders", (3, 0), (3, 1)),
		GridArea::new("Visitors", (3, 1), (3, 1)),
		GridArea::new("Locked", (0, 2), (2, 1)).locked(),
	];
	let names: Vec<_> = areas.iter().map(|area| area.id.clone()).collect();
	let board = doc.mount_component::<GridLayout>(
		stage,
		GridLayout::default()
			.areas(areas)
			.columns(6)
			.row_height(56.0)
			.label("Dashboard"),
	);
	doc.add_class(board, "b-grid");
	for name in names {
		if let Some(content) = GridLayout::content(doc, board, &name) {
			doc.append_text(content, &name);
		}
	}
	let out = readout(doc, stage, "Nothing moved yet");
	doc.on_action::<GridLayoutChange>(board, move |doc, change| {
		let places: Vec<_> = change
			.areas
			.iter()
			.map(|area| format!("{} {}:{}", area.id, area.col, area.row))
			.collect();
		doc.set_text(out, &places.join(" · "));
		true
	});
}

/// Fills a page of the nav stack, which leads one deeper.
fn nav_page(doc: &mut Document, stack: NodeId, page: NodeId, depth: usize) {
	let title = element(doc, page, Tag::Div, "b-title");
	doc.append_text(title, &format!("Page {depth}"));
	let deeper = text_button(doc, page, Button::default(), "Go deeper");
	doc.on(deeper, EventKind::Click, move |doc, _| {
		NavStack::push(doc, stack, |doc, page| nav_page(doc, stack, page, depth + 1));
	});
}

pub fn nav_stack(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Each page keeps its state and focus");
	let stack = doc.mount_component::<NavStack>(stage, NavStack::default().label("Pages"));
	doc.add_class(stack, "b-nav");
	NavStack::push(doc, stack, |doc, page| nav_page(doc, stack, page, 1));
	let out = readout(doc, stage, "1 page, 0 ahead");
	let back = text_button(doc, stage, Button::default().disabled(true), "Back");
	let forward = text_button(doc, stage, Button::default().disabled(true), "Forward");
	doc.on(back, EventKind::Click, move |doc, _| {
		NavStack::pop(doc, stack);
	});
	doc.on(forward, EventKind::Click, move |doc, _| {
		NavStack::forward(doc, stack);
	});
	doc.on_action::<NavStackChange>(stack, move |doc, change| {
		doc.set_text(out, &format!("Page {}, {} ahead", change.depth, change.ahead));
		doc.patch_component::<Button>(back, Button::default().disabled(change.depth < 2));
		doc.patch_component::<Button>(forward, Button::default().disabled(change.ahead == 0));
		true
	});
}

pub fn select(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Type to search");
	let fruit = styled_select(
		doc,
		stage,
		Select::default()
			.label("Fruit")
			.placeholder("Choose a fruit")
			.options(vec![
				SelectOption::new("apple", "Apple"),
				SelectOption::new("banana", "Banana"),
				SelectOption::new("blueberry", "Blueberry"),
				SelectOption::new("durian", "Durian (sold out)").disabled(true),
				SelectOption::new("grape", "Grape"),
				SelectOption::new("mango", "Mango"),
			]),
	);
	doc.set_attr(fruit, "id", "base-fruit");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<SelectChange>(fruit, move |doc, change| {
		doc.set_text(out, &format!("Chose {}", change.value));
		true
	});

	let stage = demo(doc, page, "A long list scrolls to its choice");
	let hours = (0..24).flat_map(|h| [0, 30].map(|m| format!("{h:02}:{m:02}")));
	styled_select(
		doc,
		stage,
		Select::default()
			.label("Time")
			.default_value("18:30")
			.options(
				hours
					.map(|time| SelectOption::new(time.clone(), time))
					.collect(),
			),
	);

	let stage = demo(doc, page, "Disabled");
	styled_select(
		doc,
		stage,
		Select::default()
			.label("Region")
			.placeholder("No regions")
			.disabled(true),
	);
}
