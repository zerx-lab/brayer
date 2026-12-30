//! Controls that take a value; each demo says what it got.

use std::rc::Rc;

use brayer::{
	icons::Icon,
	kit::{
		Button, CheckAction, CheckState, Checkbox, ColorWell, ColorWellAction, Combo, ComboAction,
		Composer, ComposerAction, ContinuousSlider, ContinuousSliderAction, FieldAction, FloatRange,
		FontField, InlineEdit, InlineEditAction, InlineSelection, NumberAction, NumberField,
		NumberRange, SearchField, Segmented, SegmentedAction, Select, SelectAction, SelectOption,
		Slider, SliderAction, Switch, SwitchAction, SwitchLayout, TextArea, TextField, form as rows,
		toast,
	},
	ui::{Document, EventKind, NodeId, RetainedComponent},
};

use super::{demo, pairs, readout, strings};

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

pub fn text_area(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Text area");
	doc.add_class(stage, "narrow");
	doc.mount_component::<TextArea>(
		stage,
		TextArea::<()>::default().label("Notes").placeholder("Write a few lines").rows(4),
	);
	let stage = demo(doc, page, "Composer: ⏎ sends, ⇧⏎ breaks the line");
	doc.add_class(stage, "narrow");
	let composer = doc.mount_component::<Composer>(
		stage,
		Composer::<()>::default().label("Message").placeholder("Send a message").min_rows(2),
	);
	let out = readout(doc, stage, "Nothing sent yet");
	doc.on_action::<ComposerAction>(composer, move |doc, action| {
		if let ComposerAction::Submit(text) = action {
			doc.set_text(out, &format!("Sent “{text}”"));
			let area = doc
				.component_state::<Composer>(composer)
				.expect("mounted")
				.area();
			area.set_value(doc, "");
		}
		true
	});
}

fn number_text(action: &NumberAction) -> String {
	match action {
		NumberAction::Int(n) => n.to_string(),
		NumberAction::Float(n) => format!("{n:.2}"),
	}
}

pub fn number_field(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Whole numbers: 512 to 65,536 in steps of 512");
	let pages = doc.mount_component::<NumberField>(
		stage,
		NumberField::<()>::default()
			.label("Page size")
			.number(4_096)
			.unit("bytes")
			.stepper(true)
			.range(NumberRange { min: 512, max: 65_536, step: 512 }),
	);
	let out = readout(doc, stage, "4096");
	echo(doc, pages, out, number_text);

	let stage = demo(doc, page, "Decimals");
	let range = FloatRange { min: 0.0, max: 1.0, step: 0.05, precision: 2 };
	let opacity = doc.mount_component::<NumberField<(), brayer::kit::FloatNumber>>(
		stage,
		NumberField::<()>::float(0.8, range).label("Opacity").stepper(true),
	);
	let out = readout(doc, stage, "0.80");
	echo(doc, opacity, out, number_text);
}

pub fn checkbox(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "States");
	for checkbox in [
		Checkbox::<()>::default().label("Off"),
		Checkbox::default().label("On").checked(true),
		Checkbox::default().label("Mixed").state(CheckState::Mixed),
		Checkbox::default().label("Disabled").disabled(true),
	] {
		doc.mount_component::<Checkbox>(stage, checkbox);
	}
	let stage = demo(doc, page, "Change");
	let agree = doc.mount_component::<Checkbox>(stage, Checkbox::<()>::default().label("Send me news"));
	let out = readout(doc, stage, "Off");
	echo(doc, agree, out, |CheckAction::Changed(on)| if *on { "On" } else { "Off" }.to_owned());
}

pub fn switch(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Compact");
	let wifi =
		doc.mount_component::<Switch>(stage, Switch::<()>::default().label("Wi-Fi").checked(true));
	let out = readout(doc, stage, "On");
	echo(doc, wifi, out, |SwitchAction::Changed(on)| if *on { "On" } else { "Off" }.to_owned());
	doc.mount_component::<Switch>(stage, Switch::<()>::default().label("Disabled").disabled(true));

	let stage = demo(doc, page, "Rows with hints");
	doc.add_class(stage, "narrow");
	for (label, hint, on) in [
		("Notifications", "Tell me when a job ends", true),
		("Sounds", "Play a sound with each notice", false),
	] {
		doc.mount_component::<Switch>(
			stage,
			Switch::<()>::default().layout(SwitchLayout::Row).label(label).hint(hint).checked(on),
		);
	}
}

pub fn segmented(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Text");
	let range = doc.mount_component::<Segmented>(
		stage,
		Segmented::default().class("mode-seg").options(pairs(["Day", "Week", "Month", "Year"])).value("Week"),
	);
	let out = readout(doc, stage, "Week");
	echo(doc, range, out, |SegmentedAction::Select(value)| value.clone());

	let stage = demo(doc, page, "Icons");
	doc.mount_component::<Segmented>(
		stage,
		Segmented::default()
			.class("mode-seg")
			.icon_option("left", Icon::AlignLeft, "Left")
			.icon_option("center", Icon::AlignCenter, "Center")
			.icon_option("right", Icon::AlignRight, "Right")
			.value("left"),
	);

	let stage = demo(doc, page, "Vertical, with a disabled option");
	doc.mount_component::<Segmented>(
		stage,
		Segmented::default()
			.class("mode-seg vertical")
			.option("free", "Free")
			.option("team", "Team")
			.disabled_option("enterprise", "Enterprise")
			.value("team")
			.vertical(true),
	);
}

pub fn select(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Select");
	let encodings = vec![
		SelectOption::new("UTF-8".to_owned(), "UTF-8"),
		SelectOption::new("UTF-16".to_owned(), "UTF-16").detail("little endian"),
		SelectOption::new("Latin-1".to_owned(), "Latin-1"),
		SelectOption::new("Big5".to_owned(), "Big5").disabled(true),
	];
	let encoding = doc.mount_component::<Select>(
		stage,
		Select::default().label("Encoding").options(encodings).value("UTF-8".to_owned()),
	);
	let out = readout(doc, stage, "UTF-8");
	echo(doc, encoding, out, |SelectAction::Change(value)| value.clone());

	let stage = demo(doc, page, "Placeholder, small and disabled");
	let tables = || ["users", "orders"].map(|t| SelectOption::new(t.to_owned(), t)).to_vec();
	for select in [
		Select::default().label("Table").placeholder("Choose a table…").options(tables()),
		Select::default().label("Small").sm(true).options(tables()).value("users".to_owned()),
		Select::default().label("Disabled").disabled(true).options(tables()).value("users".to_owned()),
	] {
		doc.mount_component::<Select>(stage, select);
	}

	let stage = demo(doc, page, "Combo: type or choose");
	let combo = doc.mount_component::<Combo>(
		stage,
		Combo::default()
			.label("Type")
			.value("TEXT")
			.suggestions(strings(["INTEGER", "TEXT", "VARCHAR(255)", "BLOB"])),
	);
	let out = readout(doc, stage, "TEXT");
	echo(doc, combo, out, |ComboAction::Change(value)| value.clone());
}

pub fn slider(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Steps");
	let sizes = ["1", "2", "4", "8", "16"];
	let cores = doc.mount_component::<Slider>(
		stage,
		Slider::<()>::new("Cores", strings(sizes)).value(2),
	);
	let out = readout(doc, stage, "4 cores");
	echo(doc, cores, out, move |action| {
		let (SliderAction::Input(i) | SliderAction::Commit(i)) = action;
		format!("{} cores", sizes[*i])
	});

	let stage = demo(doc, page, "Continuous");
	let volume = doc.mount_component::<ContinuousSlider>(
		stage,
		Slider::<()>::continuous("Volume", 0.0, 100.0, 40.0),
	);
	let out = readout(doc, stage, "40%");
	echo(doc, volume, out, |action| {
		let (ContinuousSliderAction::Input(value) | ContinuousSliderAction::Commit(value)) = action;
		format!("{value:.0}%")
	});
}

pub fn color_well(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Color");
	let well = doc.mount_component::<ColorWell>(
		stage,
		ColorWell::<()>::default()
			.label("Accent")
			.value(Some("#3d6fff".to_owned()))
			.none("Default")
			.recent(strings(["#e5484d", "#2fae74", "#6e56cf"])),
	);
	let out = readout(doc, stage, "#3d6fff");
	echo(doc, well, out, |ColorWellAction::Change(value)| {
		value.clone().unwrap_or_else(|| "Default".to_owned())
	});
}

pub fn form(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Create a project");
	doc.add_class(stage, "narrow");
	let section = rows::section(doc, stage, None);
	let name = rows::row(doc, section, "Name");
	let field = doc.mount_component::<TextField>(
		name.control,
		TextField::<()>::default().label("Name").placeholder("my-app"),
	);
	let kind = rows::row(doc, section, "Template");
	let templates = ["App", "Library", "Plugin"].map(|t| SelectOption::new(t.to_owned(), t));
	doc.mount_component::<Select>(
		kind.control,
		Select::default().label("Template").options(templates.into()).value("App".to_owned()),
	);
	let options = rows::bare(doc, section);
	doc.mount_component::<Checkbox>(
		options.control,
		Checkbox::<()>::default().label("Create a git repository").checked(true),
	);
	rows::help(doc, stage, "Names take lowercase letters, digits and dashes.");
	let create = doc.mount_component::<Button>(stage, Button::default().label("Create").accent(true));

	let name = Rc::new(name);
	let row = Rc::clone(&name);
	doc.on_action::<FieldAction>(field, move |doc, _| {
		row.set_error(doc, None);
		true
	});
	doc.on(create, EventKind::Click, move |doc, _| {
		let value = text_of(doc, field);
		let valid = !value.is_empty()
			&& value.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
		if valid {
			toast(doc, "Project created", &value);
		} else {
			name.set_error(doc, Some("Use lowercase letters, digits and dashes"));
		}
	});
}

/// The text in the [`TextField`] at `root`.
fn text_of(doc: &Document, root: NodeId) -> String {
	let state: &<TextField as RetainedComponent>::State =
		doc.component_state::<TextField>(root).expect("a text field");
	state.field().value(doc)
}
