//! The gallery's pages: the stocks app, then one page per component.

mod actions;
mod base;
mod data;
mod feedback;
mod foundations;
mod inputs;
mod navigation;

use brayer::{
	icons::Icon,
	ui::{Document, NodeId, Tag, ui},
};

use crate::stocks;

/// A page of the gallery.
pub struct Page {
	/// Names it in the address and on the command line.
	pub id:    &'static str,
	pub title: &'static str,
	/// Its sidebar heading; pages of a group are listed together.
	pub group: &'static str,
	pub icon:  Icon,
	/// One line for the page's head and the command palette.
	pub about: &'static str,
	/// Mounts one root under the view.
	pub build: fn(&mut Document, NodeId, &'static Page),
}

impl Page {
	/// Whether it shows an unstyled component, listed apart from the kit's.
	pub fn is_base(&self) -> bool {
		self.id.starts_with("base-")
	}

	/// Its heading, with the library it is of where that is not the kit.
	pub fn section(&self) -> String {
		if self.is_base() {
			format!("Base: {}", self.group)
		} else {
			self.group.to_owned()
		}
	}
}

/// A page of component demos: `fill` mounts them under the page's head.
macro_rules! demos {
	($id:literal, $title:literal, $group:ident, $icon:ident, $about:literal, $fill:path) => {
		Page {
			id:    $id,
			title: $title,
			group: $group,
			icon:  Icon::$icon,
			about: $about,
			build: |doc, view, page| {
				let root = article(doc, view, page);
				$fill(doc, root);
			},
		}
	};
}

const APPS: &str = "Apps";
const FOUNDATIONS: &str = "Foundations";
const CONTROLS: &str = "Controls";
const FIELDS: &str = "Fields";
const OVERLAYS: &str = "Overlays";
const CONTENT: &str = "Content";
const LAYOUT: &str = "Layout";
const ACTIONS: &str = "Actions";
const INPUTS: &str = "Inputs";
const DATA: &str = "Data";
const NAVIGATION: &str = "Navigation";
const FEEDBACK: &str = "Feedback";

/// Every page, in sidebar order.
pub static PAGES: &[Page] = &[
	Page {
		id:    "stocks",
		title: "Stocks",
		group: APPS,
		icon:  Icon::Chart,
		about: "A live trading screen",
		build: stocks::build,
	},
	demos!("color", "Color", FOUNDATIONS, Palette, "The theme's color tokens", foundations::color),
	demos!("type", "Typography", FOUNDATIONS, Type, "Text styles and font families", foundations::typography),
	demos!("icons", "Icons", FOUNDATIONS, Sparkle, "The built-in icon set", foundations::icons),
	demos!("base-button", "Button", CONTROLS, Cursor, "Runs an action", base::button),
	demos!("base-checkbox", "Checkbox", CONTROLS, Check, "On, off or mixed", base::checkbox),
	demos!("base-radio", "Radio group", CONTROLS, Activity, "One choice of several that all show", base::radio),
	demos!("base-toggle", "Toggle", CONTROLS, Pen, "A button that stays pressed", base::toggle),
	demos!("base-toggle-group", "Toggle group", CONTROLS, Columns, "Toggles that share one choice or several", base::toggle_group),
	demos!("base-switch", "Switch", CONTROLS, Power, "Turns a setting on or off", base::switch),
	demos!("base-select", "Select", CONTROLS, ListChecks, "One choice from a list that opens", base::select),
	demos!("base-combobox", "Combobox", FIELDS, Search, "A choice found by typing", base::combobox),
	demos!("base-input", "Input", FIELDS, Pen, "Text on one line", base::input),
	demos!("base-textarea", "Textarea", FIELDS, Note, "Text on several lines", base::textarea),
	demos!("base-number-input", "Number input", FIELDS, Hash, "A number typed or stepped", base::number_input),
	demos!("base-otp-input", "Code input", FIELDS, Keyboard, "A code of a few digits", base::otp_input),
	demos!("base-calendar", "Calendar", FIELDS, Calendar, "A day of a month", base::calendar),
	demos!("base-date-picker", "Date picker", FIELDS, Calendar, "A calendar that opens from a button", base::date_picker),
	demos!("base-time-field", "Time field", FIELDS, Hash, "A time of day, part by part", base::time_field),
	demos!("base-color-picker", "Color picker", FIELDS, Palette, "A color by area, hue or code", base::color_picker),
	demos!("base-slider", "Slider", FIELDS, Columns, "A number picked by dragging", base::slider),
	demos!("base-editor", "Editor", FIELDS, Braces, "Source code, behind the cargo feature editor", base::editor),
	demos!("base-toast", "Toast", OVERLAYS, Message, "Messages that leave by themselves", base::toast),
	demos!("base-dialog", "Dialog", OVERLAYS, Message, "Holds the page until it closes", base::dialog),
	demos!("base-alert-dialog", "Alert dialog", OVERLAYS, MessageAlert, "A dialog that wants an answer", base::alert_dialog),
	demos!("base-sheet", "Sheet", OVERLAYS, Sidebar, "A dialog on an edge of the window", base::sheet),
	demos!("base-popover", "Popover", OVERLAYS, MessageAlert, "Content anchored to its trigger", base::popover),
	demos!("base-popup", "Popup", OVERLAYS, PageMenu, "A bare surface beside any element", base::popup),
	demos!("base-tooltip", "Tooltip", OVERLAYS, Note, "A few words about a control", base::tooltip),
	demos!("base-hover-card", "Hover card", OVERLAYS, Inbox, "A preview of where something leads", base::hover_card),
	demos!("base-accordion", "Accordion", CONTENT, ListChecks, "Sections that open one at a time or together", base::accordion),
	demos!("base-collapsible", "Collapsible", CONTENT, Chev, "Content that opens under its heading", base::collapsible),
	demos!("base-tabs", "Tabs", CONTENT, Columns, "Panels that take turns", base::tabs),
	demos!("base-pagination", "Pagination", CONTENT, Hash, "Steps through numbered pages", base::pagination),
	demos!("base-link", "Link", CONTENT, Cursor, "Leads where the app decides", base::link),
	demos!("base-avatar", "Avatar", CONTENT, Palette, "A picture, or initials without one", base::avatar),
	demos!("base-table", "Table", CONTENT, Columns, "Rows under headers that sort", base::table),
	demos!("base-tree", "Tree", CONTENT, ListChecks, "Items within items", base::tree),
	demos!("base-progress", "Progress", CONTENT, Activity, "How far along something is", base::progress),
	demos!("base-resizable", "Resizable", LAYOUT, Columns, "Panels that share their room", base::resizable),
	demos!("base-grid-layout", "Grid layout", LAYOUT, Columns, "Tiles dragged and resized into place", base::grid_layout),
	demos!("base-nav-stack", "Nav stack", LAYOUT, Chev, "Pages over pages, with a way back", base::nav_stack),
	demos!("button", "Button", ACTIONS, Cursor, "Runs an action", actions::button),
	demos!("menu", "Menu", ACTIONS, PageMenu, "Actions under a button or a menu bar", actions::menu),
	demos!("toolbar", "Toolbar", ACTIONS, DockUp, "A title with its actions", actions::toolbar),
	demos!("kbd", "Keyboard", ACTIONS, Keyboard, "Shortcuts as keycaps", actions::kbd),
	demos!("text-field", "Text field", INPUTS, Pen, "One line of text", inputs::text_field),
	demos!("text-area", "Text area", INPUTS, Note, "Several lines, and a message composer", inputs::text_area),
	demos!("number-field", "Number field", INPUTS, Hash, "A number in a range", inputs::number_field),
	demos!("checkbox", "Checkbox", INPUTS, Check, "On, off or mixed", inputs::checkbox),
	demos!("switch", "Switch", INPUTS, Power, "Turns a setting on or off", inputs::switch),
	demos!("segmented", "Segmented", INPUTS, Columns, "One of a few choices", inputs::segmented),
	demos!("select", "Select", INPUTS, ListChecks, "One of many choices", inputs::select),
	demos!("slider", "Slider", INPUTS, Sliders, "A value along a track", inputs::slider),
	demos!("color-well", "Color well", INPUTS, Droplet, "Picks a color", inputs::color_well),
	demos!("form", "Form", INPUTS, Clipboard, "Labeled rows with help and errors", inputs::form),
	demos!("table", "Table", DATA, Table, "Sortable rows, drawn as they scroll into view", data::table),
	demos!("grid", "Data grid", DATA, Grid, "A spreadsheet of 100,000 rows", data::grid),
	demos!("tree", "Tree", DATA, ListTree, "A filterable hierarchy", data::tree),
	demos!("json", "JSON tree", DATA, Braces, "A foldable JSON value", data::json),
	demos!("listbox", "Listbox", DATA, List, "A keyboard-driven list with search", data::listbox),
	demos!("avatar", "Avatar", DATA, User, "A person or a workspace", data::avatar),
	demos!("badge", "Badge and chip", DATA, Tag, "Counts, labels and tones", data::badge),
	demos!("meter", "Meter", DATA, Gauge, "A share of a whole", data::meter),
	demos!("card-stack", "Card stack", DATA, Cards, "Cards in depth", data::card_stack),
	demos!("tabs", "Tabs", NAVIGATION, TabsH, "Switches between views", navigation::tabs),
	demos!("breadcrumbs", "Breadcrumbs", NAVIGATION, ChevR, "The path to a place", navigation::breadcrumbs),
	demos!("pager", "Pager", NAVIGATION, Files, "Moves through pages", navigation::pager),
	demos!("nav", "Navigation list", NAVIGATION, Sidebar, "Groups and rows of a sidebar", navigation::nav),
	demos!("split", "Split", NAVIGATION, Split, "Panes with a draggable divider", navigation::split),
	demos!("dialog", "Dialog", FEEDBACK, Message, "Asks before going on", feedback::dialog),
	demos!("popover", "Popover", FEEDBACK, MessageAlert, "Content anchored to a control", feedback::popover),
	demos!("toast", "Toast", FEEDBACK, Bell, "A brief notice", feedback::toast),
	demos!("empty", "Empty state", FEEDBACK, Inbox, "Nothing here yet, loading, or failed", feedback::empty),
	demos!("status", "Status", FEEDBACK, Activity, "State dots and a status bar", feedback::status),
];

pub fn find(id: &str) -> Option<&'static Page> {
	PAGES.iter().find(|page| page.id == id)
}

/// Mounts a demo page's head; returns the page.
fn article(doc: &mut Document, view: NodeId, page: &Page) -> NodeId {
	let root = ui!(retain doc, view =>
		<article class="demos">
			<header class="demos-head"><h1>{page.title}</h1><p>{page.about}</p></header>
		</article>
	);
	if page.is_base() {
		doc.add_class(root, "unstyled");
	}
	root
}

/// Appends a titled demo to `page`; returns the box its components go in.
fn demo(doc: &mut Document, page: NodeId, title: &str) -> NodeId {
	let section = element(doc, page, Tag::Section, "demo");
	let mut stage = NodeId::default();
	ui!(retain doc, section => <h2>{title}</h2>);
	ui!(retain doc, section => <div class="stage" ref={&mut stage}/>);
	stage
}

/// Appends an empty element.
fn element(doc: &mut Document, parent: NodeId, tag: Tag, class: &str) -> NodeId {
	let node = doc.create(tag);
	doc.add_classes(node, class);
	doc.append(parent, node);
	node
}

/// Appends a line that says what a demo's component last did.
fn readout(doc: &mut Document, parent: NodeId, text: &str) -> NodeId {
	let node = element(doc, parent, Tag::P, "readout");
	doc.set_text(node, text);
	node
}

fn strings<const N: usize>(values: [&str; N]) -> Vec<String> {
	values.map(str::to_owned).into()
}

/// Value and label pairs whose labels are their values.
fn pairs<const N: usize>(values: [&str; N]) -> Vec<(String, String)> {
	values.map(|value| (value.to_owned(), value.to_owned())).into()
}

#[cfg(test)]
mod tests {
	use std::collections::HashSet;

	use super::*;

	#[test]
	fn pages_have_their_own_ids_and_groups_stay_together() {
		let ids: HashSet<_> = PAGES.iter().map(|page| page.id).collect();
		assert_eq!(ids.len(), PAGES.len());
		let mut groups: Vec<_> = PAGES.iter().map(|page| page.group).collect();
		groups.dedup();
		assert_eq!(groups.iter().collect::<HashSet<_>>().len(), groups.len());
	}
}
