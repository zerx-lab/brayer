//! The components under real pointer and keyboard input, without a window.

use std::{cell::RefCell, rc::Rc};

use brayer_base::{
	Accordion, AccordionChange, Avatar, Button, Calendar, CalendarChange, Checkbox, CheckboxChange,
	Checked, Collapsible, CollapsibleChange, CollapsiblePanel, CollapsibleTrigger, Color,
	ColorPicker, ColorPickerChange, Combobox, ComboboxChange, Date, DatePicker, DatePickerChange,
	Dialog, DialogChange, DialogKind, GridArea, GridLayout, GridLayoutChange, HoverCard, Input,
	InputChange, Link, LinkOpen, NavStack, NavStackChange, NumberInput, NumberInputChange, OtpInput,
	OtpInputChange, Pagination, PaginationChange, Popover, PopoverChange, Popup, PopupDismiss,
	Progress, Radio, RadioGroup, RadioGroupChange, Resizable, ResizableChange, ResizablePanel,
	Select, SelectChange, SelectOption, Slider, SliderChange, Switch, SwitchChange, Tab, TabList,
	TabPanel, Table, TableColumn, TableSort, TableSortChange, Tabs, TabsChange, Time, TimeField,
	TimeFieldChange, Toast, ToastAction, Toasts, Toggle, ToggleChange, ToggleGroup,
	ToggleGroupChange, Tooltip, Tree, TreeChange, TreeItem,
};
use stencil_ui::{
	Document, EditCommand, EventKind, InputEvent, Key, Modifiers, NodeId, Physical, Pointer,
	PointerButton, Tag,
};

/// Sizes to hit, and a `display` that would show a closed surface.
const CSS: &str = "
	button { width: 100px; height: 20px }
	[role=dialog] { display: flex; width: 200px; height: 100px }
	[part=option] { height: 20px }
";

struct Page {
	doc: Document,
	now: f64,
}

impl Page {
	fn new() -> Self {
		let mut doc = Document::new();
		doc.set_viewport(800.0, 600.0, 1.0);
		assert!(doc.add_sheet("test.css", CSS).is_empty());
		Self { doc, now: 0.0 }
	}

	/// Runs a few frames as a window does: input settles and surfaces finish
	/// leaving.
	fn settle(&mut self) {
		for _ in 0..4 {
			self.now += 16.0;
			self.doc.begin_layout_batch();
			self.doc.update(self.now);
			self.doc.run_callbacks();
			self.doc.finish_layout(|_| {});
			self.doc.dispatch_pending();
		}
	}

	fn wait(&mut self, ms: f64) {
		self.now += ms;
		self.settle();
	}

	fn hover(&mut self, node: NodeId) -> (f32, f32) {
		self.settle();
		let rect = self.doc.rect_now(node).raw();
		assert!(rect.w > 0.0 && rect.h > 0.0, "nothing to point at");
		let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
		self.point(x, y);
		(x, y)
	}

	fn point(&mut self, x: f32, y: f32) {
		let mods = Modifiers::default();
		self
			.doc
			.handle_input(InputEvent::PointerMove { x, y, pointer: Pointer::MOUSE, mods });
	}

	fn click(&mut self, node: NodeId) {
		let (x, y) = self.hover(node);
		self.click_at(x, y);
	}

	fn click_at(&mut self, x: f32, y: f32) {
		self.point(x, y);
		let (button, pointer, mods) = (PointerButton::Primary, Pointer::MOUSE, Modifiers::default());
		self
			.doc
			.handle_input(InputEvent::PointerDown { x, y, button, clicks: 1, pointer, mods });
		self
			.doc
			.handle_input(InputEvent::PointerUp { x, y, button, pointer, mods });
		self.settle();
	}

	fn key_down(&mut self, key: Key, repeat: bool) {
		let (code, unshifted) = key.us_physical();
		let physical = Physical { code, unshifted };
		self.doc.handle_input(InputEvent::KeyDown {
			key,
			mods: Modifiers::default(),
			repeat,
			physical,
		});
		self.settle();
	}

	fn key_up(&mut self, key: Key) {
		let (code, unshifted) = key.us_physical();
		let physical = Physical { code, unshifted };
		self
			.doc
			.handle_input(InputEvent::KeyUp { key, mods: Modifiers::default(), physical });
		self.settle();
	}

	fn write(&mut self, text: &str) {
		self.doc.handle_input(InputEvent::Text(text.to_owned()));
		self.settle();
	}

	fn press(&mut self, key: Key) {
		self.key_down(key, false);
		self.key_up(key);
	}

	fn focus(&mut self, node: NodeId) {
		self.doc.focus(node);
		self.settle();
	}

	fn attr(&self, node: NodeId, name: &str) -> Option<String> {
		self
			.doc
			.attr(node, name)?
			.text()
			.map(|text| text.into_owned())
	}

	fn state(&self, node: NodeId) -> String {
		self.attr(node, "data-state").expect("data-state")
	}

	/// The part `name` of the component at `root`.
	fn part(&self, root: NodeId, name: &str) -> NodeId {
		self.parts(root, name)[0]
	}

	fn parts(&self, root: NodeId, name: &str) -> Vec<NodeId> {
		let selector = format!("[part={name}]");
		let mut nodes = self.doc.query_all(&selector).expect("a selector");
		nodes.retain(|&node| self.doc.ancestors(node).any(|a| a == root));
		nodes
	}

	/// What the components under the body report from now on.
	fn log<Act: Clone + 'static>(&mut self) -> Rc<RefCell<Vec<Act>>> {
		let log = Rc::new(RefCell::new(Vec::new()));
		let sink = log.clone();
		self
			.doc
			.on_action::<Act>(self.doc.body(), move |_, action| {
				sink.borrow_mut().push(action.clone());
				true
			});
		log
	}
}

fn clicks(page: &mut Page, node: NodeId) -> Rc<RefCell<u32>> {
	let count = Rc::new(RefCell::new(0));
	let sink = count.clone();
	page
		.doc
		.on(node, EventKind::Click, move |_, _| *sink.borrow_mut() += 1);
	count
}

#[test]
fn a_disabled_button_is_not_clicked_and_neither_is_what_holds_it() {
	let mut page = Page::new();
	let body = page.doc.body();
	let row = page.doc.create(Tag::Div);
	page.doc.append(body, row);
	let button = page
		.doc
		.mount_component::<Button>(row, Button::default().disabled(true));
	let (own, outer) = (clicks(&mut page, button), clicks(&mut page, row));
	page.click(button);
	page.focus(button);
	assert_eq!(page.doc.focused(), None);
	assert_eq!((*own.borrow(), *outer.borrow()), (0, 0));

	page
		.doc
		.patch_component::<Button>(button, Button::default());
	page.click(button);
	page.press(Key::Enter);
	page.press(Key::Space);
	assert_eq!((*own.borrow(), *outer.borrow()), (3, 3));
}

#[test]
fn a_toggle_flips_itself_unless_controlled() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<ToggleChange>();
	let own = page.doc.mount_component::<Toggle>(body, Toggle::default());
	let given = page
		.doc
		.mount_component::<Toggle>(body, Toggle::default().pressed(false));
	page.click(own);
	page.click(given);
	assert_eq!((page.state(own), page.state(given)), ("on".into(), "off".into()));
	assert_eq!(*log.borrow(), [ToggleChange { target: own, pressed: true }, ToggleChange {
		target:  given,
		pressed: true,
	},]);
}

#[test]
fn a_mixed_checkbox_is_checked_by_a_click() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<CheckboxChange>();
	let checkbox = page
		.doc
		.mount_component::<Checkbox>(body, Checkbox::default().default_checked(Checked::Mixed));
	assert_eq!(page.attr(checkbox, "aria-checked").as_deref(), Some("mixed"));
	page.click(checkbox);
	page.press(Key::Space);
	let asked: Vec<_> = log.borrow().iter().map(|change| change.checked).collect();
	assert_eq!(asked, [true, false]);
	assert_eq!(Checkbox::checked_of(&page.doc, checkbox), Checked::Off);
}

/// Radios `a`, `b` (disabled) and `c`, each in a box of its own.
fn radios(page: &mut Page, props: RadioGroup) -> (NodeId, [NodeId; 3]) {
	let body = page.doc.body();
	let group = page.doc.mount_component::<RadioGroup>(body, props);
	let radios = ["a", "b", "c"].map(|value| {
		let row = page.doc.create(Tag::Div);
		page.doc.append(group, row);
		let props = Radio::default().value(value).disabled(value == "b");
		page.doc.mount_component::<Radio>(row, props)
	});
	page.settle();
	(group, radios)
}

#[test]
fn a_radio_group_is_one_tab_stop_and_arrows_choose() {
	let mut page = Page::new();
	let log = page.log::<RadioGroupChange>();
	let (group, [a, b, c]) = radios(&mut page, RadioGroup::default());
	page.press(Key::Tab);
	assert_eq!(page.doc.focused(), Some(a), "nothing chosen: the first");
	assert_eq!(RadioGroup::value_of(&page.doc, group), Some(""));
	page.press(Key::Down);
	assert_eq!(page.doc.focused(), Some(c), "past the disabled one");
	page.press(Key::Down);
	assert_eq!(page.doc.focused(), Some(a), "around the end");
	page.press(Key::Up);
	page.click(b);
	assert_eq!(RadioGroup::value_of(&page.doc, group), Some("c"));
	assert_eq!([a, b, c].map(|radio| page.state(radio)), ["unchecked", "unchecked", "checked"]);
	assert_eq!([a, c].map(|radio| page.attr(radio, "tabindex")), [
		Some("-1".into()),
		Some("0".into())
	]);
	let chosen: Vec<_> = log
		.borrow()
		.iter()
		.map(|change| change.value.clone())
		.collect();
	assert_eq!(chosen, ["c", "a", "c"]);
}

#[test]
fn a_controlled_radio_group_waits_for_the_app() {
	let mut page = Page::new();
	let log = page.log::<RadioGroupChange>();
	let (group, [a, _, c]) = radios(&mut page, RadioGroup::default().value("a"));
	page.click(c);
	assert_eq!(page.state(a), "checked");
	assert_eq!(*log.borrow(), [RadioGroupChange { target: group, value: "c".into() }]);
	page
		.doc
		.patch_component::<RadioGroup>(group, RadioGroup::default().value("c"));
	assert_eq!(page.state(c), "checked");
	page
		.doc
		.patch_component::<RadioGroup>(group, RadioGroup::default().value("c").disabled(true));
	page.click(a);
	assert_eq!(log.borrow().len(), 1, "a disabled group takes no clicks");
}

#[test]
fn a_toggle_group_keeps_one_on_or_many() {
	for multiple in [false, true] {
		let mut page = Page::new();
		let body = page.doc.body();
		let log = page.log::<ToggleGroupChange>();
		let group = page
			.doc
			.mount_component::<ToggleGroup>(body, ToggleGroup::default().multiple(multiple));
		let [a, b] = ["a", "b"].map(|value| {
			page
				.doc
				.mount_component::<Toggle>(group, Toggle::default().value(value))
		});
		page.click(a);
		page.press(Key::Right);
		assert_eq!(page.doc.focused(), Some(b));
		assert_eq!(ToggleGroup::value_of(&page.doc, group), ["a"], "arrows only move");
		page.press(Key::Space);
		let both: &[&str] = if multiple { &["a", "b"] } else { &["b"] };
		assert_eq!(ToggleGroup::value_of(&page.doc, group), both);
		assert_eq!(Toggle::is_pressed(&page.doc, a), multiple);
		page.click(b);
		assert_eq!(page.state(b), "off");
		assert_eq!(log.borrow().len(), 3);
	}
}

/// A collapsible under `parent`: itself, its trigger and its panel.
fn collapsible(page: &mut Page, parent: NodeId, props: Collapsible) -> [NodeId; 3] {
	let root = page.doc.mount_component::<Collapsible>(parent, props);
	let trigger = page
		.doc
		.mount_component::<CollapsibleTrigger>(root, CollapsibleTrigger::default());
	let panel = page
		.doc
		.mount_component::<CollapsiblePanel>(root, CollapsiblePanel::default());
	page.doc.append_text(panel, "Content");
	page.settle();
	[root, trigger, panel]
}

#[test]
fn a_collapsible_shows_and_hides_its_panel() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<CollapsibleChange>();
	let [root, trigger, panel] = collapsible(&mut page, body, Collapsible::default());
	assert!(page.doc.attr(panel, "hidden").is_some());
	page.click(trigger);
	assert!(Collapsible::is_open(&page.doc, root));
	assert!(page.doc.attr(panel, "hidden").is_none());
	assert_eq!(page.attr(trigger, "aria-expanded").as_deref(), Some("true"));
	page.press(Key::Space);
	assert!(page.doc.attr(panel, "hidden").is_some());
	let asked: Vec<_> = log.borrow().iter().map(|change| change.open).collect();
	assert_eq!(asked, [true, false]);

	page
		.doc
		.patch_component::<Collapsible>(root, Collapsible::default().open(true));
	page.settle();
	page.click(trigger);
	assert_eq!(page.state(panel), "open", "controlled: the app has not agreed");
}

#[test]
fn an_accordion_keeps_one_open_or_many() {
	for multiple in [false, true] {
		let mut page = Page::new();
		let body = page.doc.body();
		let log = page.log::<AccordionChange>();
		let accordion = page.doc.mount_component::<Accordion>(
			body,
			Accordion::default()
				.multiple(multiple)
				.default_value(vec!["a".to_owned()]),
		);
		let [a, b, c] = ["a", "b", "c"].map(|value| {
			let props = Collapsible::default().value(value).disabled(value == "b");
			collapsible(&mut page, accordion, props)
		});
		assert_eq!([a, b, c].map(|[_, _, panel]| page.state(panel)), ["open", "closed", "closed"]);
		page.focus(a[1]);
		page.press(Key::Down);
		assert_eq!(page.doc.focused(), Some(c[1]), "past the disabled one");
		page.press(Key::Enter);
		assert_eq!(page.state(c[2]), "open");
		assert_eq!(Collapsible::is_open(&page.doc, a[0]), multiple);
		page.press(Key::Enter);
		assert_eq!(page.state(c[2]), "closed");
		assert_eq!(log.borrow().len(), 2);
	}
}

/// Tabs `a`, `b` (disabled) and `c` with their panels.
fn tabs(page: &mut Page, props: Tabs) -> (NodeId, [NodeId; 3], [NodeId; 3]) {
	let body = page.doc.body();
	let root = page.doc.mount_component::<Tabs>(body, props);
	let list = page
		.doc
		.mount_component::<TabList>(root, TabList::default());
	let values = ["a", "b", "c"];
	let tabs = values.map(|value| {
		let props = Tab::default().value(value).disabled(value == "b");
		page.doc.mount_component::<Tab>(list, props)
	});
	let panels = values.map(|value| {
		page
			.doc
			.mount_component::<TabPanel>(root, TabPanel::default().value(value))
	});
	page.settle();
	(root, tabs, panels)
}

#[test]
fn tabs_start_at_the_first_and_arrows_choose() {
	let mut page = Page::new();
	let log = page.log::<TabsChange>();
	let (root, [a, b, c], panels) = tabs(&mut page, Tabs::default());
	assert_eq!(Tabs::value_of(&page.doc, root), Some("a"));
	page.press(Key::Tab);
	assert_eq!(page.doc.focused(), Some(a));
	page.press(Key::Right);
	assert_eq!(page.doc.focused(), Some(c));
	assert_eq!(panels.map(|panel| page.doc.attr(panel, "hidden").is_none()), [false, false, true]);
	page.press(Key::Tab);
	assert_eq!(page.doc.focused(), Some(panels[2]), "one Tab stop, then the panel");
	page.click(b);
	assert_eq!(*log.borrow(), [TabsChange { target: root, value: "c".into() }]);
}

#[test]
fn manual_tabs_move_first_and_choose_on_enter() {
	let mut page = Page::new();
	let (root, [_, _, c], _) = tabs(&mut page, Tabs::default().manual(true));
	page.press(Key::Tab);
	page.press(Key::End);
	assert_eq!(page.doc.focused(), Some(c));
	assert_eq!(Tabs::value_of(&page.doc, root), Some("a"));
	page.press(Key::Enter);
	assert_eq!(Tabs::value_of(&page.doc, root), Some("c"));
}

#[test]
fn a_link_reports_where_it_leads_unless_disabled() {
	let mut page = Page::new();
	assert!(
		page
			.doc
			.add_sheet("a.css", "a { display: block; height: 20px }")
			.is_empty()
	);
	let body = page.doc.body();
	let log = page.log::<LinkOpen>();
	let link = page
		.doc
		.mount_component::<Link>(body, Link::default().href("app:settings"));
	page.click(link);
	page.focus(link);
	page.press(Key::Enter);
	let open = LinkOpen { target: link, href: "app:settings".into() };
	assert_eq!(*log.borrow(), [open.clone(), open]);
	page
		.doc
		.patch_component::<Link>(link, Link::default().href("app:settings").disabled(true));
	page.click(link);
	assert_eq!(log.borrow().len(), 2);
}

#[test]
fn pagination_moves_focus_with_the_page_and_stops_at_the_ends() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<PaginationChange>();
	let root = page
		.doc
		.mount_component::<Pagination>(body, Pagination::default().count(9));
	page.settle();
	let previous = page.part(root, "previous");
	page.click(previous);
	assert!(log.borrow().is_empty(), "there is no page before the first");

	let last = *page.parts(root, "page").last().expect("a last page");
	page.click(last);
	assert_eq!(Pagination::page_of(&page.doc, root), 9);
	let focused = page.doc.focused().expect("focus stays in the pages");
	assert_eq!(page.doc.text_content(focused), "9");
	assert_eq!(page.attr(focused, "aria-current").as_deref(), Some("page"));
	page.click(previous);
	assert_eq!(Pagination::page_of(&page.doc, root), 8);

	page
		.doc
		.patch_component::<Pagination>(root, Pagination::default().count(3));
	assert_eq!(Pagination::page_of(&page.doc, root), 3, "fewer pages: the last there is");
}

#[test]
fn app_rules_win_over_the_reset_whatever_their_specificity() {
	let mut page = Page::new();
	let body = page.doc.body();
	let button = page.doc.mount_component::<Button>(body, Button::default());
	page.settle();
	let width = page.doc.rect_now(button).raw().w;
	assert!(
		page
			.doc
			.add_sheet("app.css", "* { padding-left: 200px }")
			.is_empty()
	);
	page.settle();
	assert!(page.doc.rect_now(button).raw().w > width);
}

#[test]
fn a_switch_flips_itself_and_reports_it() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<SwitchChange>();
	let switch = page
		.doc
		.mount_component::<Switch>(body, Switch::default().default_checked(true));
	assert_eq!(page.state(switch), "checked");
	page.click(switch);
	assert_eq!(page.state(switch), "unchecked");
	assert_eq!(page.attr(switch, "aria-checked").as_deref(), Some("false"));
	page.press(Key::Space);
	assert!(Switch::is_checked(&page.doc, switch));
	assert_eq!(*log.borrow(), [SwitchChange { target: switch, checked: false }, SwitchChange {
		target:  switch,
		checked: true,
	},]);
	// A patch keeps the state of an uncontrolled switch.
	page
		.doc
		.patch_component::<Switch>(switch, Switch::default().label("Wi-Fi"));
	assert_eq!(page.state(switch), "checked");
}

#[test]
fn a_controlled_switch_waits_for_the_app() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<SwitchChange>();
	let switch = page
		.doc
		.mount_component::<Switch>(body, Switch::default().checked(false));
	page.click(switch);
	page.click(switch);
	assert_eq!(page.state(switch), "unchecked");
	assert!(log.borrow().iter().all(|change| change.checked));
	assert_eq!(log.borrow().len(), 2);
	page
		.doc
		.patch_component::<Switch>(switch, Switch::default().checked(true));
	assert_eq!(page.state(switch), "checked");
}

/// A trigger, its popover and a button in it.
fn popover(page: &mut Page, props: impl FnOnce(Popover) -> Popover) -> [NodeId; 3] {
	let body = page.doc.body();
	let trigger = page.doc.mount_component::<Button>(body, Button::default());
	let popover = page
		.doc
		.mount_component::<Popover>(body, props(Popover::default().trigger(trigger)));
	let inside = page
		.doc
		.mount_component::<Button>(popover, Button::default());
	page.settle();
	[trigger, popover, inside]
}

#[test]
fn a_popover_takes_focus_and_gives_it_back() {
	let mut page = Page::new();
	let [trigger, popover, inside] = popover(&mut page, |p| p);
	assert_eq!(page.doc.rect_now(popover).raw().h, 0.0, "hidden, whatever its display");
	assert_eq!(page.attr(trigger, "aria-expanded").as_deref(), Some("false"));

	page.click(trigger);
	assert_eq!(page.doc.focused(), Some(inside));
	assert_eq!(page.state(popover), "open");
	assert_eq!(page.attr(popover, "data-side").as_deref(), Some("below"));
	assert_eq!(page.attr(trigger, "aria-expanded").as_deref(), Some("true"));
	let (above, below) = (page.doc.rect_now(trigger).raw(), page.doc.rect_now(popover).raw());
	assert!(below.y >= above.y + above.h);

	page.press(Key::Escape);
	assert_eq!(page.state(popover), "closed");
	assert_eq!(page.doc.focused(), Some(trigger));
	assert!(page.doc.attr(popover, "hidden").is_some());
}

#[test]
fn a_popover_closes_from_its_trigger_and_from_outside() {
	let mut page = Page::new();
	let log = page.log::<PopoverChange>();
	let [trigger, popover, inside] = popover(&mut page, |p| p);
	page.click(trigger);
	page.click(inside);
	assert!(Popover::is_open(&page.doc, popover), "a press inside keeps it");
	page.click(trigger);
	assert!(!Popover::is_open(&page.doc, popover), "closed once, not reopened");
	page.click(trigger);
	page.click_at(700.0, 500.0);
	assert!(!Popover::is_open(&page.doc, popover));
	let opened: Vec<_> = log.borrow().iter().map(|change| change.open).collect();
	assert_eq!(opened, [true, false, true, false]);
}

#[test]
fn a_controlled_popover_waits_for_the_app() {
	let mut page = Page::new();
	let log = page.log::<PopoverChange>();
	let [trigger, popover, _] = popover(&mut page, |p| p.open(true));
	assert_eq!(page.state(popover), "open");
	page.press(Key::Escape);
	assert_eq!(page.state(popover), "open");
	assert_eq!(*log.borrow(), [PopoverChange { target: popover, open: false }]);
	page
		.doc
		.patch_component::<Popover>(popover, Popover::default().trigger(trigger).open(false));
	page.settle();
	assert_eq!(page.state(popover), "closed");
	assert_eq!(page.doc.focused(), Some(trigger));
}

#[test]
fn a_popover_reopened_while_leaving_stays() {
	let mut page = Page::new();
	assert!(
		page
			.doc
			.add_sheet(
				"exit.css",
				"[role=dialog] { transition: opacity 200ms } [role=dialog][data-state=closed] { \
				 opacity: 0 }",
			)
			.is_empty()
	);
	let [trigger, popover, inside] = popover(&mut page, |p| p);
	page.click(trigger);
	page.wait(300.0);
	page.press(Key::Escape);
	assert!(page.doc.is_exiting(popover), "drawn until its transition ends");
	page.click(trigger);
	page.wait(300.0);
	assert!(page.doc.attr(popover, "hidden").is_none());
	assert!(page.doc.attr(popover, "inert").is_none());
	assert_eq!(page.doc.focused(), Some(inside));
	page.press(Key::Escape);
	page.wait(300.0);
	assert!(page.doc.attr(popover, "hidden").is_some());
}

/// Two buttons and a closed popup beside the first.
fn popup(page: &mut Page) -> ([NodeId; 2], NodeId) {
	let body = page.doc.body();
	let anchors =
		[(); 2].map(|()| page.doc.mount_component::<Button>(body, Button::default()));
	let popup = page
		.doc
		.mount_component::<Popup>(body, Popup::default().anchor(anchors[0]));
	page
		.doc
		.set_style(popup, "display: flex; width: 200px; height: 100px");
	page.settle();
	(anchors, popup)
}

#[test]
fn a_popup_leaves_focus_and_closing_to_the_app() {
	let mut page = Page::new();
	let log = page.log::<PopupDismiss>();
	let ([anchor, _], popup) = popup(&mut page);
	assert_eq!(page.doc.rect_now(popup).raw().h, 0.0, "hidden, whatever its display");

	page.focus(anchor);
	let props = Popup::default().anchor(anchor);
	page
		.doc
		.patch_component::<Popup>(popup, props.clone().open(true));
	page.settle();
	assert_eq!(page.state(popup), "open");
	assert_eq!(page.attr(popup, "data-side").as_deref(), Some("below"));
	assert_eq!(page.doc.focused(), Some(anchor));

	page.click(popup);
	page.click(anchor);
	assert!(log.borrow().is_empty(), "neither is outside");
	page.press(Key::Escape);
	page.click_at(700.0, 500.0);
	assert_eq!(*log.borrow(), [
		PopupDismiss { target: popup, outside: false },
		PopupDismiss { target: popup, outside: true },
	]);
	assert!(Popup::is_open(&page.doc, popup), "only the app closes it");
	assert!(page.doc.attr(popup, "hidden").is_none());

	page.doc.patch_component::<Popup>(popup, props);
	page.settle();
	assert_eq!(page.state(popup), "closed");
	assert!(page.doc.attr(popup, "hidden").is_some());
}

#[test]
fn an_open_popup_moves_to_a_new_anchor() {
	let mut page = Page::new();
	let log = page.log::<PopupDismiss>();
	let ([first, second], popup) = popup(&mut page);
	page.doc.set_style(second, "position: fixed; left: 400px; top: 300px");
	for anchor in [first, second] {
		page
			.doc
			.patch_component::<Popup>(popup, Popup::default().anchor(anchor).open(true));
		page.settle();
		let (at, surface) = (page.doc.rect_now(anchor).raw(), page.doc.rect_now(popup).raw());
		assert_eq!((surface.x.max(8.0), surface.y), (at.x.max(8.0), at.y + at.h + 4.0));
	}
	page.click(second);
	assert!(log.borrow().is_empty(), "the new anchor is not outside");
	page.click(first);
	assert_eq!(log.borrow().len(), 1, "the old one is");
}

/// A trigger, its dialog and two buttons in it, with a button behind.
fn dialog(page: &mut Page, props: Dialog) -> (NodeId, NodeId, [NodeId; 2], NodeId) {
	assert!(
		page
			.doc
			.add_sheet("dialog.css", "[part=popup] { width: 200px; height: 100px }")
			.is_empty()
	);
	let body = page.doc.body();
	let [trigger, behind] =
		[(); 2].map(|()| page.doc.mount_component::<Button>(body, Button::default()));
	let dialog = page
		.doc
		.mount_component::<Dialog>(body, props.trigger(trigger));
	let popup = page.part(dialog, "popup");
	let inside = [(); 2].map(|()| page.doc.mount_component::<Button>(popup, Button::default()));
	page.settle();
	(trigger, dialog, inside, behind)
}

#[test]
fn a_dialog_keeps_focus_and_input_until_it_closes() {
	let mut page = Page::new();
	let log = page.log::<DialogChange>();
	let (trigger, dialog, [first, second], behind) = dialog(&mut page, Dialog::default());
	let missed = clicks(&mut page, behind);
	let (x, y) = page.hover(behind);
	page.click(trigger);
	assert!(Dialog::is_open(&page.doc, dialog));
	assert_eq!(page.doc.focused(), Some(first));
	page.press(Key::Tab);
	assert_eq!(page.doc.focused(), Some(second));
	page.press(Key::Tab);
	assert_eq!(page.doc.focused(), Some(first), "Tab stays inside");
	page.press(Key::Escape);
	assert!(!Dialog::is_open(&page.doc, dialog));
	assert_eq!(page.doc.focused(), Some(trigger));

	page.click(trigger);
	page.click(second);
	assert!(Dialog::is_open(&page.doc, dialog), "a press inside keeps it");
	page.doc.focus(first);
	page.click_at(x.max(700.0), y.max(500.0));
	assert!(!Dialog::is_open(&page.doc, dialog), "a press on the backdrop closes it");
	assert_eq!(*missed.borrow(), 0);
	let asked: Vec<_> = log.borrow().iter().map(|change| change.open).collect();
	assert_eq!(asked, [true, false, true, false]);
}

#[test]
fn an_alert_dialog_wants_an_answer() {
	let mut page = Page::new();
	let props = Dialog::default().kind(DialogKind::Alert);
	let (trigger, dialog, ..) = dialog(&mut page, props);
	page.click(trigger);
	page.click_at(700.0, 500.0);
	assert!(Dialog::is_open(&page.doc, dialog));
	let popup = page.part(dialog, "popup");
	assert_eq!(page.attr(popup, "role").as_deref(), Some("alertdialog"));
	Dialog::set_open(&mut page.doc, dialog, false);
	page.settle();
	assert!(page.doc.attr(dialog, "hidden").is_some());
	assert_eq!(page.doc.focused(), Some(trigger));
}

#[test]
fn a_select_in_a_dialog_closes_alone() {
	let mut page = Page::new();
	let (trigger, dialog, ..) = dialog(&mut page, Dialog::default());
	let popup = page.part(dialog, "popup");
	let select = page
		.doc
		.mount_component::<Select>(popup, Select::default().options(fruit()));
	page.click(trigger);
	let button = page.part(select, "trigger");
	page.click(button);
	assert!(Select::is_open(&page.doc, select));
	page.press(Key::Escape);
	assert!(!Select::is_open(&page.doc, select));
	assert!(Dialog::is_open(&page.doc, dialog));
	page.press(Key::Escape);
	assert!(!Dialog::is_open(&page.doc, dialog));
}

/// Two triggers with a tooltip each.
fn tooltips(page: &mut Page) -> ([NodeId; 2], [NodeId; 2]) {
	assert!(
		page
			.doc
			.add_sheet("tip.css", "[role=tooltip] { width: 50px; height: 20px }")
			.is_empty()
	);
	let body = page.doc.body();
	let triggers = [(); 2].map(|()| page.doc.mount_component::<Button>(body, Button::default()));
	let tips = triggers.map(|trigger| {
		page
			.doc
			.mount_component::<Tooltip>(body, Tooltip::default().trigger(trigger))
	});
	page.settle();
	(triggers, tips)
}

#[test]
fn a_tooltip_waits_for_the_pointer_and_the_next_does_not() {
	let mut page = Page::new();
	let ([a, b], [tip_a, tip_b]) = tooltips(&mut page);
	page.hover(a);
	page.settle();
	assert_eq!(page.state(tip_a), "closed");
	page.wait(500.0);
	assert_eq!(page.state(tip_a), "open");
	page.hover(b);
	page.settle();
	assert_eq!((page.state(tip_a), page.state(tip_b)), ("closed".into(), "open".into()));
	page.point(700.0, 500.0);
	page.wait(400.0);
	page.hover(a);
	page.settle();
	assert_eq!(page.state(tip_a), "closed", "the wait is back after a pause");
	page.click(a);
	page.wait(600.0);
	assert_eq!(page.state(tip_a), "closed", "a press is not a question");
}

#[test]
fn a_tooltip_shows_on_keyboard_focus_until_escape() {
	let mut page = Page::new();
	let ([a, _], [tip, _]) = tooltips(&mut page);
	page.press(Key::Tab);
	assert_eq!(page.doc.focused(), Some(a));
	assert_eq!(page.state(tip), "open");
	page.press(Key::Escape);
	assert_eq!(page.state(tip), "closed");
	page.press(Key::Tab);
	page.settle();
	assert_eq!(page.state(tip), "closed");
}

#[test]
fn a_hover_card_stays_while_the_pointer_is_on_it() {
	let mut page = Page::new();
	assert!(
		page
			.doc
			.add_sheet("card.css", ".card { width: 100px; height: 60px }")
			.is_empty()
	);
	let body = page.doc.body();
	let trigger = page.doc.mount_component::<Button>(body, Button::default());
	let card = page
		.doc
		.mount_component::<HoverCard>(body, HoverCard::default().trigger(trigger));
	page.doc.add_class(card, "card");
	page.hover(trigger);
	page.wait(600.0);
	assert_eq!(page.state(card), "open");
	page.hover(card);
	page.wait(1000.0);
	assert_eq!(page.state(card), "open", "over the gap and on the card");
	page.point(700.0, 500.0);
	page.settle();
	assert_eq!(page.state(card), "open", "a moment to come back");
	page.wait(300.0);
	assert_eq!(page.state(card), "closed");
}

fn matching_fruit() -> Vec<SelectOption> {
	vec![
		SelectOption::new("apple", "Apple"),
		SelectOption::new("grape", "Grape"),
		SelectOption::new("rare", "Grapefruit").disabled(true),
		SelectOption::new("pine", "Pineapple"),
	]
}

fn active(page: &Page, root: NodeId) -> Vec<usize> {
	let options = page.parts(root, "option");
	let on = |&i: &usize| page.doc.attr(options[i], "data-active").is_some();
	(0..options.len()).filter(on).collect()
}

#[test]
fn a_combobox_finds_by_typing_and_keeps_focus_in_its_input() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<ComboboxChange>();
	let root = page
		.doc
		.mount_component::<Combobox>(body, Combobox::default().options(matching_fruit()));
	page.settle();
	let [input, status, empty] = ["input", "status", "empty"].map(|part| page.part(root, part));
	let options = page.parts(root, "option");
	page.focus(input);
	assert!(!Combobox::is_open(&page.doc, root), "focus alone opens nothing");

	page.write("APP");
	let shown = |page: &Page| {
		let on = |&i: &usize| page.doc.attr(options[i], "hidden").is_none();
		(0..options.len()).filter(on).collect::<Vec<_>>()
	};
	assert_eq!(shown(&page), [0, 3]);
	assert_eq!(active(&page, root), [0]);
	page.press(Key::Down);
	assert_eq!(active(&page, root), [3], "over what is filtered out");
	assert_eq!(page.doc.text_content(status), "Pineapple");
	page.press(Key::Down);
	assert_eq!(active(&page, root), [0], "around");
	page.click(options[3]);
	assert_eq!(page.doc.focused(), Some(input));
	assert_eq!(page.doc.input_value(input), "Pineapple");
	assert!(!Combobox::is_open(&page.doc, root));

	page.press(Key::Down);
	assert_eq!(shown(&page), [0, 1, 2, 3], "opened by a key, all show");
	assert_eq!(active(&page, root), [3], "from the chosen one");
	page.press(Key::Escape);
	assert!(!Combobox::is_open(&page.doc, root));
	page.write("zz");
	assert!(page.doc.attr(empty, "hidden").is_none());
	page.press(Key::Enter);
	page.doc.blur();
	page.settle();
	assert_eq!(page.doc.input_value(input), "Pineapple", "left: the chosen one again");

	page.focus(input);
	for command in [EditCommand::SelectAll, EditCommand::DeleteBackward] {
		page.doc.handle_input(InputEvent::Command(command));
		page.settle();
	}
	page.doc.blur();
	page.settle();
	assert_eq!(Combobox::value_of(&page.doc, root), None, "emptied: nothing");
	let seen: Vec<_> = log
		.borrow()
		.iter()
		.map(|change| change.value.clone())
		.collect();
	assert_eq!(seen, ["pine", ""]);
}

#[test]
fn toasts_leave_by_themselves_but_not_under_the_pointer() {
	let mut page = Page::new();
	assert!(
		page
			.doc
			.add_sheet("toast.css", "[part=toast] { width: 200px; height: 60px }")
			.is_empty()
	);
	let body = page.doc.body();
	let log = page.log::<ToastAction>();
	let root = page
		.doc
		.mount_component::<Toasts>(body, Toasts::default().limit(2));
	let push = |page: &mut Page, toast: Toast| {
		let node = Toasts::push(&mut page.doc, root, toast).expect("a stack");
		page.settle();
		node
	};
	let count = |page: &Page| page.parts(root, "toast").len();
	page.point(1.0, 1.0);
	push(&mut page, Toast::default().title("One").timeout(1000.0));
	page.wait(700.0);
	assert_eq!(count(&page), 1);
	page.wait(400.0);
	assert_eq!(count(&page), 0);

	let two = push(&mut page, Toast::default().title("Two").timeout(1000.0));
	page.hover(two);
	page.wait(5000.0);
	assert_eq!(count(&page), 1, "held");
	page.point(1.0, 1.0);
	page.wait(1100.0);
	assert_eq!(count(&page), 0);

	let undo = Toast::default()
		.title("Deleted")
		.action("Undo")
		.timeout(0.0);
	let kept = push(&mut page, undo);
	push(&mut page, Toast::default().title("Four").urgent(true));
	page.wait(60_000.0);
	assert_eq!(page.parts(root, "toast"), [kept], "0 stays");
	let action = page.part(root, "action");
	page.click(action);
	assert_eq!(*log.borrow(), [ToastAction { toast: kept }]);
	assert_eq!(count(&page), 0);

	for _ in 0..3 {
		push(&mut page, Toast::default().title("More"));
	}
	assert_eq!(count(&page), 2, "the oldest made room");
}

fn date(year: i32, month: u8, day: u8) -> Date {
	Date::new(year, month, day).expect("a day")
}

/// The accessible name of what has focus.
fn focused_label(page: &Page) -> String {
	let node = page.doc.focused().expect("focus");
	page.attr(node, "aria-label").expect("a label")
}

#[test]
fn a_calendar_moves_by_keys_and_chooses_only_days_it_may() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<CalendarChange>();
	let props = Calendar::default()
		.default_value(date(2026, 8, 12))
		.today(date(2026, 8, 10))
		.min(date(2026, 7, 20))
		.max(date(2026, 9, 5))
		.blocked(|day| day.weekday() >= 5);
	let root = page.doc.mount_component::<Calendar>(body, props);
	page.settle();
	let days = page.parts(root, "day");
	assert_eq!(page.attr(days[0], "aria-label").as_deref(), Some("July 27, 2026"));
	assert_eq!(page.state(days[16]), "checked", "the 12th");
	assert!(page.doc.attr(days[14], "data-today").is_some());

	Calendar::focus(&mut page.doc, root);
	page.settle();
	page.press(Key::End);
	assert_eq!(focused_label(&page), "August 16, 2026");
	page.press(Key::Enter);
	assert!(log.borrow().is_empty(), "a blocked Sunday");
	page.press(Key::Right);
	page.press(Key::Enter);
	assert_eq!(Calendar::value_of(&page.doc, root), Some(date(2026, 8, 17)));
	page.press(Key::PageDown);
	assert_eq!(focused_label(&page), "September 5, 2026", "no further than the last");
	assert_eq!(page.doc.text_content(page.part(root, "title")), "September 2026");
	let next = page.part(root, "next");
	assert!(page.doc.attr(next, "disabled").is_some());

	let previous = page.part(root, "previous");
	page.click(previous);
	assert_eq!(page.doc.text_content(page.part(root, "title")), "August 2026");
	page.click(days[2]);
	assert_eq!(page.doc.text_content(page.part(root, "title")), "July 2026", "a day of July");
	let seen: Vec<_> = log.borrow().iter().map(|change| change.value).collect();
	assert_eq!(seen, [date(2026, 8, 17), date(2026, 7, 29)]);
}

#[test]
fn a_date_picker_opens_on_its_day_and_closes_with_a_choice() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<DatePickerChange>();
	let calendars = page.log::<CalendarChange>();
	let calendar = Calendar::default().today(date(2026, 8, 10));
	let root = page.doc.mount_component::<DatePicker>(
		body,
		DatePicker::default()
			.calendar(calendar)
			.placeholder("Pick a day"),
	);
	page.settle();
	let [trigger, text, popup] = ["trigger", "value", "popup"].map(|part| page.part(root, part));
	assert_eq!(page.doc.text_content(text), "Pick a day");
	page.click(trigger);
	assert_eq!(page.state(popup), "open");
	assert_eq!(focused_label(&page), "August 10, 2026");
	page.press(Key::Down);
	page.press(Key::Enter);
	assert_eq!(page.state(popup), "closed");
	assert_eq!(page.doc.focused(), Some(trigger));
	assert_eq!(page.doc.text_content(text), "2026-08-17");
	page.click(trigger);
	assert_eq!(focused_label(&page), "August 17, 2026");
	page.press(Key::Enter);
	assert_eq!(page.state(popup), "closed", "the same day again");
	assert_eq!(log.borrow().len(), 1);
	assert!(calendars.borrow().is_empty(), "the calendar inside is its own affair");
}

#[test]
fn a_time_field_types_steps_and_goes_on() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<TimeFieldChange>();
	let time = |h, m| Time::new(h, m, 0).expect("a time");
	let root = page
		.doc
		.mount_component::<TimeField>(body, TimeField::default().default_value(time(9, 59)));
	page.settle();
	let segments = page.parts(root, "segment");
	page.focus(segments[0]);
	page.press(Key::Char('2'));
	assert_eq!(page.doc.focused(), Some(segments[0]), "another digit fits");
	page.press(Key::Char('1'));
	assert_eq!(page.doc.focused(), Some(segments[1]));
	page.press(Key::Up);
	assert_eq!(TimeField::value_of(&page.doc, root), Some(time(21, 0)), "around, no carry");
	page.press(Key::Char('7'));
	assert_eq!(TimeField::value_of(&page.doc, root), Some(time(21, 7)));
	page.press(Key::Left);
	page.press(Key::Char('5'));
	assert_eq!(TimeField::value_of(&page.doc, root), Some(time(5, 7)));
	assert_eq!(page.doc.focused(), Some(segments[1]), "nothing fits after 5");
	assert_eq!(log.borrow().len(), 5);

	let root = page.doc.mount_component::<TimeField>(
		body,
		TimeField::default()
			.default_value(time(0, 30))
			.twelve_hour(true),
	);
	page.settle();
	let segments = page.parts(root, "segment");
	assert_eq!(page.doc.text_content(segments[0]), "12");
	page.focus(segments[0]);
	page.press(Key::Char('p'));
	assert_eq!(TimeField::value_of(&page.doc, root), Some(time(12, 30)));
	page.press(Key::Char('0'));
	page.press(Key::Char('3'));
	assert_eq!(TimeField::value_of(&page.doc, root), Some(time(15, 30)));
	page.focus(segments[0]);
	page.press(Key::Backspace);
	assert_eq!(TimeField::value_of(&page.doc, root), Some(time(12, 30)));
}

#[test]
fn a_tree_opens_and_moves_by_keys() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<TreeChange>();
	let items = vec![
		TreeItem::new("src", "src").children(vec![
			TreeItem::new("ui", "ui").children(vec![TreeItem::new("app", "app.rs")]),
			TreeItem::new("main", "main.rs"),
		]),
		TreeItem::new("readme", "README.md"),
	];
	let root = page
		.doc
		.mount_component::<Tree>(body, Tree::default().items(items));
	page.settle();
	let rows = page.parts(root, "item");
	let shown = |page: &Page| {
		let on = |&i: &usize| page.doc.attr(rows[i], "hidden").is_none();
		(0..rows.len()).filter(on).collect::<Vec<_>>()
	};
	assert_eq!(shown(&page), [0, 4]);
	assert_eq!(page.attr(rows[0], "tabindex").as_deref(), Some("0"));
	page.focus(rows[0]);
	page.press(Key::Right);
	assert_eq!(shown(&page), [0, 1, 3, 4]);
	page.press(Key::Right);
	page.press(Key::Right);
	page.press(Key::Right);
	assert_eq!(page.doc.focused(), Some(rows[2]), "in, open, in");
	page.press(Key::Enter);
	assert_eq!(Tree::value_of(&page.doc, root), "app");
	page.press(Key::Down);
	assert_eq!(page.doc.focused(), Some(rows[3]));
	page.press(Key::Left);
	assert_eq!(page.doc.focused(), Some(rows[0]), "out");

	page.focus(rows[2]);
	let arrow = page.parts(rows[0], "arrow")[0];
	page
		.doc
		.add_sheet("arrow.css", "[part=arrow] { display: inline-block; width: 10px; height: 10px }");
	page.click(arrow);
	assert_eq!(shown(&page), [0, 4]);
	assert_eq!(page.doc.focused(), Some(rows[0]));
	assert_eq!(Tree::value_of(&page.doc, root), "app", "the arrow chooses nothing");
	page.click(rows[4]);
	assert_eq!(Tree::value_of(&page.doc, root), "readme");
	let selects = log
		.borrow()
		.iter()
		.filter(|change| matches!(change, TreeChange::Select { .. }))
		.count();
	assert_eq!((selects, log.borrow().len()), (2, 5));
}

#[test]
fn a_handle_moves_room_between_its_panels_within_their_limits() {
	let mut page = Page::new();
	let css = "#split { width: 412px; height: 50px }";
	assert!(page.doc.add_sheet("split.css", css).is_empty());
	let body = page.doc.body();
	let log = page.log::<ResizableChange>();
	let panels = vec![
		ResizablePanel::new(1.0).min(60.0),
		ResizablePanel::new(2.0).min(100.0),
		ResizablePanel::new(1.0),
	];
	let root = page
		.doc
		.mount_component::<Resizable>(body, Resizable::default().panels(panels));
	page.doc.set_attr(root, "id", "split");
	let handles = page.parts(root, "handle");
	let (x, y) = page.hover(handles[0]);
	let widths = |page: &Page| {
		let width = |node| page.doc.rect_now(node).raw().w.round();
		page
			.parts(root, "panel")
			.into_iter()
			.map(width)
			.collect::<Vec<_>>()
	};
	assert_eq!(widths(&page), [100.0, 200.0, 100.0]);
	let (button, pointer, mods) = (PointerButton::Primary, Pointer::MOUSE, Modifiers::default());
	page
		.doc
		.handle_input(InputEvent::PointerDown { x, y, button, clicks: 1, pointer, mods });
	page.point(x + 30.0, y);
	page.settle();
	assert_eq!(widths(&page), [130.0, 170.0, 100.0]);
	page.point(x + 300.0, y);
	page.settle();
	assert_eq!(widths(&page), [200.0, 100.0, 100.0], "the next one keeps its least");
	page.point(x, y);
	page
		.doc
		.handle_input(InputEvent::PointerUp { x, y, button, pointer, mods });
	page.settle();
	page.point(x + 50.0, y);
	page.settle();
	assert_eq!(widths(&page), [100.0, 200.0, 100.0], "released");
	assert_eq!(log.borrow().last().map(|change| change.done), Some(true));

	page.press(Key::Right);
	assert_eq!(widths(&page), [116.0, 184.0, 100.0]);
	page.press(Key::Home);
	assert_eq!(widths(&page), [60.0, 240.0, 100.0]);
	let total: f32 = Resizable::sizes(&page.doc, root).iter().sum();
	assert!((total - 4.0).abs() < 1e-4, "shares add up as before");
}

#[test]
fn a_color_is_picked_by_area_hue_code_and_swatch() {
	let mut page = Page::new();
	let css = "[part=area] { flex: none; width: 100px; height: 100px } [part=hue] { width: 100px; \
	           height: 10px }";
	assert!(page.doc.add_sheet("color.css", css).is_empty());
	let body = page.doc.body();
	let log = page.log::<ColorPickerChange>();
	let red = Color { r: 255, g: 0, b: 0 };
	let green = Color { r: 0, g: 128, b: 0 };
	let root = page.doc.mount_component::<ColorPicker>(
		body,
		ColorPicker::default()
			.default_value(red)
			.swatches(vec![green]),
	);
	page.settle();
	let [trigger, area, hue, code, swatch] =
		["trigger", "area", "hue", "code", "swatch"].map(|part| page.part(root, part));
	assert_eq!(page.attr(trigger, "aria-label").as_deref(), Some("Color: #ff0000"));
	page.click(trigger);
	page.click(area);
	assert_eq!(ColorPicker::value_of(&page.doc, root), Some(Color { r: 128, g: 64, b: 64 }));
	assert_eq!(page.doc.input_value(code), "#804040");
	page.click(swatch);
	assert_eq!(ColorPicker::value_of(&page.doc, root), Some(green));
	assert_eq!(page.attr(swatch, "aria-pressed").as_deref(), Some("true"));
	page.focus(hue);
	page.press(Key::Home);
	assert_eq!(ColorPicker::value_of(&page.doc, root), Some(Color { r: 128, g: 0, b: 0 }));

	page.focus(code);
	page
		.doc
		.handle_input(InputEvent::Command(EditCommand::SelectAll));
	page.write("#36");
	assert_eq!(page.doc.input_value(code), "#36", "left alone while typed");
	page.write("f");
	assert_eq!(ColorPicker::value_of(&page.doc, root), Some(Color { r: 0x33, g: 0x66, b: 0xff }));
	assert_eq!(page.doc.input_value(code), "#36f");
	page.focus(area);
	assert_eq!(page.doc.input_value(code), "#3366ff", "written out when left");
	assert!(log.borrow().iter().all(|change| change.target == root));
}

#[test]
fn a_nav_stack_goes_back_to_the_focus_it_left() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<NavStackChange>();
	let root = page
		.doc
		.mount_component::<NavStack>(body, NavStack::default());
	let build = |doc: &mut Document, page: NodeId| {
		doc.mount_component::<Button>(page, Button::default());
		doc.mount_component::<Button>(page, Button::default());
	};
	let push = |page: &mut Page| {
		let node = NavStack::push(&mut page.doc, root, build).expect("a stack");
		page.settle();
		node
	};
	let first = push(&mut page);
	assert!(!NavStack::pop(&mut page.doc, root), "the first stays");
	let second_button = page.doc.children(first)[1];
	page.focus(second_button);
	let second = push(&mut page);
	assert!(page.doc.attr(first, "hidden").is_some());
	assert_eq!(page.doc.focused(), Some(second));
	let third = push(&mut page);
	assert!(NavStack::pop_to_root(&mut page.doc, root));
	page.settle();
	assert_eq!(page.doc.focused(), Some(second_button));
	assert!(NavStack::forward(&mut page.doc, root));
	page.settle();
	assert!(page.doc.attr(second, "hidden").is_none());
	assert!(page.doc.attr(third, "hidden").is_some());
	push(&mut page);
	assert!(!NavStack::forward(&mut page.doc, root), "a push forgets them");
	assert!(!page.doc.is_attached(third));
	NavStack::replace(&mut page.doc, root, build);
	page.settle();
	assert_eq!(page.parts(root, "page").len(), 3);
	let seen: Vec<_> = log.borrow().iter().map(|c| (c.depth, c.ahead)).collect();
	assert_eq!(seen, [(1, 0), (2, 0), (3, 0), (1, 2), (2, 1), (3, 0), (3, 0)]);
}

#[test]
fn a_grid_item_is_dragged_resized_and_moved_by_keys() {
	let mut page = Page::new();
	// Four columns of 92 + 8 px, rows of 40 + 8.
	assert!(
		page
			.doc
			.add_sheet("grid.css", "#grid { width: 392px }")
			.is_empty()
	);
	let body = page.doc.body();
	let log = page.log::<GridLayoutChange>();
	let areas = vec![
		GridArea::new("a", (0, 0), (2, 1)),
		GridArea::new("b", (2, 0), (2, 1)).min_span(2, 1),
		GridArea::new("lock", (0, 1), (1, 1)).locked(),
	];
	let root = page
		.doc
		.mount_component::<GridLayout>(body, GridLayout::default().areas(areas).columns(4));
	page.doc.set_attr(root, "id", "grid");
	let content = GridLayout::content(&page.doc, root, "a").expect("an item");
	let button = page
		.doc
		.mount_component::<Button>(content, Button::default());
	page.settle();
	let items = page.parts(root, "item");
	let place = |page: &Page, i: usize| {
		let area = &GridLayout::areas_of(&page.doc, root)[i];
		(area.col, area.row, area.col_span, area.row_span)
	};
	let (pointer, mods) = (Pointer::MOUSE, Modifiers::default());
	let primary = PointerButton::Primary;
	let down = |page: &mut Page, x: f32, y: f32| {
		page.point(x, y);
		page.doc.handle_input(InputEvent::PointerDown {
			x,
			y,
			button: primary,
			clicks: 1,
			pointer,
			mods,
		});
		page.settle();
	};
	let up = |page: &mut Page, x: f32, y: f32| {
		page
			.doc
			.handle_input(InputEvent::PointerUp { x, y, button: primary, pointer, mods });
		page.settle();
	};
	let at = page.doc.rect_now(items[0]).raw();
	assert_eq!((at.w, at.h), (192.0, 40.0));

	let (x, y) = (at.x + 150.0, at.y + 30.0);
	down(&mut page, x, y);
	page.point(x + 190.0, y);
	page.settle();
	assert_eq!(place(&page, 0), (2, 0, 2, 1));
	assert_eq!(place(&page, 1), (2, 1, 2, 1), "makes room at once");
	assert_eq!(page.doc.rect_now(items[0]).raw().x, at.x + 190.0, "under the pointer");
	assert!(log.borrow().is_empty(), "not before it is let go");
	page.press(Key::Escape);
	assert_eq!(place(&page, 0), (0, 0, 2, 1), "given up");
	up(&mut page, x + 190.0, y);
	assert!(log.borrow().is_empty());

	down(&mut page, x, y);
	page.point(x + 190.0, y);
	up(&mut page, x + 190.0, y);
	assert_eq!(log.borrow().len(), 1);
	assert_eq!(place(&page, 0), (2, 0, 2, 1));

	let corner = page.parts(items[1], "resize")[0];
	let (x, y) = page.hover(corner);
	down(&mut page, x, y);
	page.point(x - 150.0, y + 50.0);
	up(&mut page, x - 150.0, y + 50.0);
	assert_eq!(place(&page, 1), (2, 1, 2, 2), "no narrower than its least");

	page.focus(items[0]);
	page.press(Key::Down);
	assert_eq!(place(&page, 0), (2, 2, 2, 1), "past the one below");
	assert_eq!(place(&page, 1), (2, 0, 2, 2));
	page.focus(items[2]);
	page.press(Key::Right);
	assert_eq!(place(&page, 2), (0, 1, 1, 1), "locked");
	assert_eq!(log.borrow().len(), 3);
	page.click(button);
	assert_eq!(log.borrow().len(), 3, "a control keeps its press");
}

#[test]
fn a_table_header_sorts_and_turns_around() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<TableSortChange>();
	let columns = vec![
		TableColumn::new("name", "Name").sortable(),
		TableColumn::new("size", "Size").sortable(),
		TableColumn::new("note", "Note"),
	];
	let root = page
		.doc
		.mount_component::<Table>(body, Table::default().columns(columns.clone()));
	page.settle();
	let sorts = page.parts(root, "sort");
	assert_eq!(sorts.len(), 2);
	page.click(sorts[1]);
	page.click(sorts[1]);
	page.click(sorts[0]);
	let seen: Vec<_> = log
		.borrow()
		.iter()
		.map(|change| (change.sort.key.clone(), change.sort.descending))
		.collect();
	let sort = |key: &str, descending| (key.to_owned(), descending);
	assert_eq!(seen, [sort("size", false), sort("size", true), sort("name", false)]);
	let headers = page.doc.query_all("th").expect("a selector");
	assert_eq!(page.state(headers[0]), "ascending");
	assert_eq!(page.state(headers[1]), "none");
	assert_eq!(page.attr(headers[2], "aria-sort"), None);

	let fixed = TableSort { key: "size".to_owned(), descending: true };
	page
		.doc
		.patch_component::<Table>(root, Table::default().columns(columns).sort(fixed));
	page.click(sorts[0]);
	assert_eq!(page.state(headers[1]), "descending", "controlled");
}

#[test]
fn an_avatar_keeps_its_initials_under_the_picture() {
	let mut page = Page::new();
	let body = page.doc.body();
	let props = || Avatar::default().name("Grace Hopper");
	let root = page
		.doc
		.mount_component::<Avatar>(body, props().src("missing.png"));
	page.settle();
	let fallback = page.part(root, "fallback");
	assert_eq!(page.doc.text_content(fallback), "GH");
	assert_eq!(page.parts(root, "image").len(), 1);
	page
		.doc
		.patch_component::<Avatar>(root, props().fallback("+3"));
	page.settle();
	assert_eq!(page.doc.text_content(fallback), "+3");
	assert!(page.parts(root, "image").is_empty());
	assert_eq!(page.attr(root, "aria-label").as_deref(), Some("Grace Hopper"));
}

#[test]
fn a_slider_follows_the_pointer_past_its_ends_and_steps_with_keys() {
	let mut page = Page::new();
	assert!(
		page
			.doc
			.add_sheet("slider.css", "[role=slider] { width: 200px; height: 20px }")
			.is_empty()
	);
	let body = page.doc.body();
	let log = page.log::<SliderChange>();
	let slider = page
		.doc
		.mount_component::<Slider>(body, Slider::default().max(1.0).step(0.1));
	let (x, y) = page.hover(slider);
	let (button, pointer, mods) = (PointerButton::Primary, Pointer::MOUSE, Modifiers::default());
	page
		.doc
		.handle_input(InputEvent::PointerDown { x, y, button, clicks: 1, pointer, mods });
	assert_eq!(Slider::value_of(&page.doc, slider), Some(0.5));
	page.point(x - 38.0, y + 300.0);
	assert_eq!(Slider::value_of(&page.doc, slider), Some(0.3), "to a step, without noise");
	page.point(x + 900.0, y);
	page
		.doc
		.handle_input(InputEvent::PointerUp { x, y, button, pointer, mods });
	page.settle();
	page.point(x, y);
	assert_eq!(Slider::value_of(&page.doc, slider), Some(1.0), "released: no longer follows");
	let seen: Vec<_> = log.borrow().iter().map(|c| (c.value, c.done)).collect();
	assert_eq!(seen, [(0.5, false), (0.3, false), (1.0, false), (1.0, true)]);

	page.press(Key::Right);
	assert_eq!(log.borrow().len(), 4, "at the end nothing changes");
	page.press(Key::Left);
	assert_eq!(page.attr(slider, "aria-valuenow").as_deref(), Some("0.9"));
	page
		.doc
		.patch_component::<Slider>(slider, Slider::default().value(20.0));
	page.press(Key::Home);
	assert_eq!(Slider::value_of(&page.doc, slider), Some(20.0), "controlled");
	assert_eq!(log.borrow().last().map(|change| change.value), Some(0.0));
}

#[test]
fn an_input_reports_edits_and_enter() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<InputChange>();
	let input = page
		.doc
		.mount_component::<Input>(body, Input::default().default_value("a"));
	page.focus(input);
	page.press(Key::End);
	page.write("b");
	page.press(Key::Enter);
	let seen: Vec<_> = log
		.borrow()
		.iter()
		.map(|change| (change.value.clone(), change.submit))
		.collect();
	assert_eq!(seen, [("ab".to_owned(), false), ("ab".to_owned(), true)]);
	page
		.doc
		.patch_component::<Input>(input, Input::default().value(""));
	assert_eq!(Input::value_of(&page.doc, input), "");
}

#[test]
fn a_number_input_counts_what_is_typed_when_it_is_left() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<NumberInputChange>();
	let root = page.doc.mount_component::<NumberInput>(
		body,
		NumberInput::default().default_value(8.0).min(0.0).max(10.0),
	);
	let after = page.doc.mount_component::<Button>(body, Button::default());
	page.settle();
	let [input, less, more] = ["input", "decrement", "increment"].map(|part| page.part(root, part));
	page.focus(input);
	page.press(Key::Up);
	page.press(Key::Up);
	page.press(Key::Up);
	assert_eq!(page.doc.input_value(input), "10");
	assert!(page.doc.attr(more, "disabled").is_some(), "at the most it can be");
	page.click(less);
	assert_eq!(NumberInput::value_of(&page.doc, root), Some(9.0));

	page.focus(input);
	page.doc.set_input_value(input, "250");
	assert_eq!(NumberInput::value_of(&page.doc, root), Some(9.0), "not while typing");
	page.press(Key::Enter);
	assert_eq!(page.doc.input_value(input), "10", "kept in range");
	page.doc.set_input_value(input, "ten");
	page.press(Key::Tab);
	page.settle();
	assert_eq!(page.doc.focused(), Some(after), "Tab passes over the step buttons");
	assert_eq!(page.doc.input_value(input), "10", "no number: the last one again");
	let seen: Vec<_> = log.borrow().iter().map(|change| change.value).collect();
	assert_eq!(seen, [9.0, 10.0, 9.0, 10.0]);
}

#[test]
fn a_code_takes_digits_only_and_as_many_as_it_has() {
	let mut page = Page::new();
	let body = page.doc.body();
	let log = page.log::<OtpInputChange>();
	let root = page
		.doc
		.mount_component::<OtpInput>(body, OtpInput::default().length(4));
	let input = page.part(root, "input");
	page.focus(input);
	page.write("1");
	page.write("x");
	let states = |page: &Page| {
		let slots = page.parts(root, "slot");
		slots
			.into_iter()
			.map(|slot| page.state(slot))
			.collect::<Vec<_>>()
	};
	assert_eq!(states(&page), ["filled", "active", "empty", "empty"]);
	page.write("2-3 456");
	assert_eq!(OtpInput::value_of(&page.doc, root), "1234");
	assert_eq!(log.borrow().last().map(|change| change.complete), Some(true));
	OtpInput::set_value(&mut page.doc, root, "");
	page.settle();
	assert_eq!(states(&page), ["active", "empty", "empty", "empty"]);
}

#[test]
fn progress_tells_its_part_done() {
	let mut page = Page::new();
	assert!(
		page
			.doc
			.add_sheet(
				"bar.css",
				"[role=progressbar] { width: 200px } [part=indicator] { height: 4px; width: \
				 calc(var(--value, 0) * 100%) }",
			)
			.is_empty()
	);
	let body = page.doc.body();
	let bar = page
		.doc
		.mount_component::<Progress>(body, Progress::default().value(30.0).max(120.0));
	let indicator = page.part(bar, "indicator");
	page.settle();
	assert_eq!(page.doc.rect_now(indicator).raw().w, 50.0);
	page
		.doc
		.patch_component::<Progress>(bar, Progress::default().value(900.0));
	assert_eq!(page.state(bar), "complete");
	assert_eq!(page.attr(bar, "aria-valuenow").as_deref(), Some("100"));
	page
		.doc
		.patch_component::<Progress>(bar, Progress::default());
	page.settle();
	assert_eq!(page.state(bar), "indeterminate");
	assert_eq!(page.attr(bar, "aria-valuenow"), None);
}

fn fruit() -> Vec<SelectOption> {
	vec![
		SelectOption::new("apple", "Apple"),
		SelectOption::new("apricot", "Apricot").disabled(true),
		SelectOption::new("banana", "Banana"),
		SelectOption::new("blood", "Blood orange"),
		SelectOption::new("blue", "Blueberry"),
	]
}

fn select(page: &mut Page, props: Select) -> (NodeId, NodeId, Vec<NodeId>) {
	let body = page.doc.body();
	let root = page
		.doc
		.mount_component::<Select>(body, props.options(fruit()));
	page.settle();
	let trigger = page.part(root, "trigger");
	(root, trigger, page.parts(root, "option"))
}

#[test]
fn a_select_shows_its_choice_or_its_placeholder() {
	let mut page = Page::new();
	let log = page.log::<SelectChange>();
	let (root, trigger, options) = select(&mut page, Select::default().placeholder("Fruit"));
	assert_eq!(page.doc.text_content(trigger), "Fruit");
	assert!(page.doc.attr(trigger, "data-placeholder").is_some());

	page.click(trigger);
	assert_eq!(page.doc.focused(), Some(options[0]));
	page.click(options[1]);
	assert!(Select::is_open(&page.doc, root), "a disabled option is not chosen");
	page.click(options[2]);
	assert!(!Select::is_open(&page.doc, root));
	assert_eq!(page.doc.text_content(trigger), "Banana");
	assert!(page.doc.attr(trigger, "data-placeholder").is_none());
	assert_eq!(page.attr(options[2], "aria-selected").as_deref(), Some("true"));
	assert_eq!(page.doc.focused(), Some(trigger));

	// Choosing it again closes the list and reports nothing.
	page.click(trigger);
	assert_eq!(page.doc.focused(), Some(options[2]));
	page.click(options[2]);
	assert!(!Select::is_open(&page.doc, root));
	assert_eq!(*log.borrow(), [SelectChange { target: root, value: "banana".into() }]);
}

#[test]
fn arrows_skip_disabled_options_and_stop_at_the_ends() {
	let mut page = Page::new();
	let (_, trigger, options) = select(&mut page, Select::default());
	page.focus(trigger);
	page.press(Key::Down);
	for (key, at) in [
		(Key::Up, 0),
		(Key::Down, 2),
		(Key::Up, 0),
		(Key::End, 4),
		(Key::Down, 4),
		(Key::PageUp, 0),
		(Key::PageDown, 4),
		(Key::Home, 0),
	] {
		page.press(key);
		assert_eq!(page.doc.focused(), Some(options[at]), "{key:?}");
	}
}

#[test]
fn enter_and_space_open_and_choose_once() {
	for key in [Key::Enter, Key::Space] {
		let mut page = Page::new();
		let (root, trigger, _) = select(&mut page, Select::default());
		page.focus(trigger);
		page.press(key);
		assert!(Select::is_open(&page.doc, root), "{key:?} opens");
		page.press(Key::End);
		page.press(key);
		assert!(!Select::is_open(&page.doc, root), "{key:?} chooses without reopening");
		assert_eq!(Select::value_of(&page.doc, root), Some("blue"));
		assert_eq!(page.doc.focused(), Some(trigger));
	}
}

#[test]
fn enter_held_down_opens_without_choosing() {
	let mut page = Page::new();
	let (root, trigger, _) = select(&mut page, Select::default());
	page.focus(trigger);
	page.key_down(Key::Enter, false);
	page.key_down(Key::Enter, true);
	page.key_down(Key::Enter, true);
	page.key_up(Key::Enter);
	assert!(Select::is_open(&page.doc, root));
	assert_eq!(Select::value_of(&page.doc, root), None);
}

#[test]
fn typing_searches_labels() {
	let mut page = Page::new();
	let (root, trigger, options) = select(&mut page, Select::default());
	page.focus(trigger);
	page.press(Key::Char('b'));
	assert!(Select::is_open(&page.doc, root), "typing opens the list");
	assert_eq!(page.doc.focused(), Some(options[2]));
	page.press(Key::Char('b'));
	assert_eq!(page.doc.focused(), Some(options[3]), "the letter again: the next one");

	page.wait(600.0);
	for c in "blood".chars() {
		page.press(Key::Char(c));
	}
	page.press(Key::Space);
	page.press(Key::Char('o'));
	assert_eq!(page.doc.focused(), Some(options[3]));
	assert!(Select::is_open(&page.doc, root), "a space in the search chooses nothing");

	page.wait(600.0);
	page.press(Key::Char('a'));
	assert_eq!(page.doc.focused(), Some(options[0]));
	page.press(Key::Char('p'));
	page.press(Key::Char('r'));
	assert_eq!(page.doc.focused(), Some(options[0]), "a disabled option is not found");
}

#[test]
fn escape_tab_and_a_press_outside_close_without_choosing() {
	let mut page = Page::new();
	let (root, trigger, _) = select(&mut page, Select::default());
	let body = page.doc.body();
	let after = page.doc.mount_component::<Button>(body, Button::default());
	page.click(trigger);
	page.press(Key::Down);
	page.press(Key::Escape);
	assert!(!Select::is_open(&page.doc, root));
	assert_eq!(page.doc.focused(), Some(trigger));

	page.press(Key::Down);
	page.press(Key::Tab);
	assert!(!Select::is_open(&page.doc, root));
	assert_eq!(page.doc.focused(), Some(after), "Tab goes on from the trigger");

	page.click(trigger);
	page.click_at(700.0, 500.0);
	assert!(!Select::is_open(&page.doc, root));
	assert_eq!(Select::value_of(&page.doc, root), None);
}

#[test]
fn the_pointer_makes_an_option_current_unless_disabled() {
	let mut page = Page::new();
	let (_, trigger, options) = select(&mut page, Select::default());
	page.click(trigger);
	page.hover(options[3]);
	assert_eq!(page.doc.focused(), Some(options[3]));
	page.hover(options[1]);
	assert_eq!(page.doc.focused(), Some(options[3]));
}

#[test]
fn a_controlled_select_waits_for_the_app() {
	let mut page = Page::new();
	let log = page.log::<SelectChange>();
	let (root, trigger, options) = select(&mut page, Select::default().value("apple"));
	page.click(trigger);
	page.click(options[4]);
	assert_eq!(Select::value_of(&page.doc, root), Some("apple"));
	assert_eq!(*log.borrow(), [SelectChange { target: root, value: "blue".into() }]);
	page
		.doc
		.patch_component::<Select>(root, Select::default().options(fruit()).value("blue"));
	assert_eq!(page.doc.text_content(trigger), "Blueberry");
}

#[test]
fn an_open_select_survives_new_options_and_closes_when_disabled() {
	let mut page = Page::new();
	let (root, trigger, _) = select(&mut page, Select::default());
	page.click(trigger);
	let fewer = || vec![SelectOption::new("kiwi", "Kiwi")];
	page
		.doc
		.patch_component::<Select>(root, Select::default().options(fewer()));
	page.settle();
	let options = page.parts(root, "option");
	assert_eq!(options.len(), 1);
	assert_eq!(page.doc.focused(), Some(options[0]));
	page.press(Key::Down);
	assert_eq!(page.doc.focused(), Some(options[0]));

	page
		.doc
		.patch_component::<Select>(root, Select::default().options(fewer()).disabled(true));
	page.settle();
	assert!(!Select::is_open(&page.doc, root));
	page.click(trigger);
	assert!(!Select::is_open(&page.doc, root));
	page.doc.patch_component::<Select>(root, Select::default());
	page.click(trigger);
	page.press(Key::Down);
	assert!(Select::is_open(&page.doc, root), "an empty list opens and takes keys");
}

#[cfg(feature = "editor")]
mod editor {
	use brayer_base::{Editor, EditorChange};

	use super::*;

	fn editor(page: &mut Page, props: Editor) -> [NodeId; 2] {
		let body = page.doc.body();
		let root = page.doc.mount_component::<Editor>(body, props);
		page.doc.set_style(root, "width: 400px; height: 200px");
		page.settle();
		[root, page.part(root, "editor")]
	}

	fn text(page: &Page, root: NodeId) -> String {
		Editor::value_of(&page.doc, root).expect("an editor")
	}

	#[test]
	fn an_editor_reports_edits_and_takes_a_new_value() {
		let mut page = Page::new();
		let log = page.log::<EditorChange>();
		let [root, _] = editor(
			&mut page,
			Editor::default()
				.language("rust")
				.default_value("fn a() {}"),
		);
		Editor::focus(&mut page.doc, root);
		page.write("x");
		assert_eq!(text(&page, root), "xfn a() {}");
		assert_eq!(*log.borrow(), [EditorChange { target: root }]);

		page
			.doc
			.patch_component::<Editor>(root, Editor::default().language("json").value("{}"));
		page.settle();
		assert_eq!(text(&page, root), "{}");
		page
			.doc
			.patch_component::<Editor>(root, Editor::default().language("rust"));
		page.settle();
		assert_eq!(text(&page, root), "{}", "another language keeps the text");
	}

	#[test]
	fn tab_indents_and_leaves_after_escape() {
		let mut page = Page::new();
		let [root, code] = editor(&mut page, Editor::default().tab_size(2).default_value("a"));
		let body = page.doc.body();
		let next = page.doc.mount_component::<Button>(body, Button::default());
		Editor::focus(&mut page.doc, root);
		page.press(Key::Tab);
		assert_eq!(text(&page, root), "  a");
		assert_eq!(page.doc.focused(), Some(code));
		page.press(Key::Escape);
		page.press(Key::Tab);
		assert_eq!(text(&page, root), "  a");
		assert_eq!(page.doc.focused(), Some(next));

		Editor::focus(&mut page.doc, root);
		page.press(Key::Tab);
		assert_eq!(text(&page, root), "    a", "coming back, Tab indents again");
		assert_eq!(page.doc.focused(), Some(code));
	}

	#[test]
	fn a_read_only_editor_refuses_text_and_lets_tab_pass() {
		let mut page = Page::new();
		let [root, code] = editor(&mut page, Editor::default().read_only(true).default_value("a"));
		let body = page.doc.body();
		let next = page.doc.mount_component::<Button>(body, Button::default());
		assert_eq!(page.attr(code, "aria-readonly").as_deref(), Some("true"));
		Editor::focus(&mut page.doc, root);
		page.write("x");
		assert_eq!(text(&page, root), "a");
		page.press(Key::Tab);
		assert_eq!(text(&page, root), "a");
		assert_eq!(page.doc.focused(), Some(next));
	}
}

#[test]
fn fields_have_no_look_of_their_own() {
	let mut page = Page::new();
	let body = page.doc.body();
	let input = page.doc.mount_component::<Input>(body, Input::default());
	let area = page
		.doc
		.mount_component::<Input>(body, Input::default().multiline(true));
	let number = page
		.doc
		.mount_component::<NumberInput>(body, NumberInput::default());
	let combobox = page
		.doc
		.mount_component::<Combobox>(body, Combobox::default());
	let fields = [input, area, page.part(number, "input"), page.part(combobox, "input")];
	for field in fields {
		page
			.doc
			.set_style(field, "box-sizing: content-box; width: 100px; height: 20px");
	}
	page.settle();
	for field in fields {
		let rect = page.doc.rect_now(field).raw();
		assert_eq!((rect.w, rect.h), (100.0, 20.0), "a border or padding is left");
	}
}

#[test]
fn a_select_in_a_popover_closes_alone() {
	let mut page = Page::new();
	let [trigger, popover, _] = popover(&mut page, |p| p);
	let select = page
		.doc
		.mount_component::<Select>(popover, Select::default().options(fruit()));
	page.click(trigger);
	let button = page.part(select, "trigger");
	page.click(button);
	assert!(Select::is_open(&page.doc, select));
	page.press(Key::Escape);
	assert!(!Select::is_open(&page.doc, select));
	assert!(Popover::is_open(&page.doc, popover));
	assert_eq!(page.doc.focused(), Some(button));
	page.click(button);
	let options = page.parts(select, "option");
	page.click(options[2]);
	assert_eq!(Select::value_of(&page.doc, select), Some("banana"));
	assert!(Popover::is_open(&page.doc, popover));
}
