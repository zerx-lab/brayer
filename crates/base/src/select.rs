//! One of many choices from a list that opens under its button, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, ScrollBlock, Sheet, Tag,
	placement::Side,
	sheet,
	top_layer::{Anchor, AnchorPlacement, AnchorSizing},
};

use crate::overlay;

/// A pause this long, in ms, starts the typed search over.
const TYPING_PAUSE: f64 = 500.0;
/// Options Page Up and Page Down move by.
const PAGE: usize = 10;
/// The list is as wide as the trigger or wider, and scrolls when this much
/// height is left beside it, in px.
pub const SIZING: AnchorSizing = AnchorSizing::Menu { min_room: 120.0 };

/// A choice of a [`Select`] or a [`Combobox`](crate::Combobox).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
	/// Identifies it in [`Select::value`] and [`SelectChange`].
	pub value:    String,
	/// Its text, which typing searches.
	pub label:    String,
	/// Shown, but not to be chosen.
	pub disabled: bool,
}

impl SelectOption {
	/// An option that can be chosen.
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { value: value.into(), label: label.into(), disabled: false }
	}

	/// Sets whether it is disabled.
	#[must_use]
	pub const fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;
		self
	}
}

/// ```html
/// <div>
///   <button part="trigger" role="combobox"><span part="value"></span></button>
///   <div part="list" role="listbox"><div part="option" role="option"></div></div>
/// </div>
/// ```
///
/// Children go in the trigger after the value (an arrow). `data-state` is
/// `open` or `closed` on the trigger and the list, `checked` or `unchecked` on
/// an option. The trigger has `data-placeholder` while nothing is chosen.
///
/// The current option has focus: style it with `:focus`. Arrows, Home, End,
/// Page Up and Page Down move it, typing searches the labels, Enter and Space
/// choose, Escape and Tab close.
#[derive(Clone, Debug, Props)]
pub struct Select {
	/// The choices, each value once.
	options:       Vec<SelectOption>,
	/// Controls the chosen value; one no option has, such as `""`, chooses
	/// nothing.
	#[prop(into)]
	value:         Option<String>,
	/// The first value of an uncontrolled select.
	#[prop(into)]
	default_value: String,
	/// Shown while nothing is chosen.
	#[prop(into)]
	placeholder:   String,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
	/// Ignores clicks and leaves the Tab order.
	disabled:      bool,
	/// The side of the trigger to try first.
	#[prop(default = Side::Below)]
	side:          Side,
	/// Space between the trigger and the list, in px.
	#[prop(default = 4.0)]
	gap:           f32,
	/// Space kept from the window's edges, in px.
	#[prop(default = 8.0)]
	margin:        f32,
}

/// The user chose another option of a [`Select`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectChange {
	/// The select.
	pub target: NodeId,
	/// The chosen option's value.
	pub value:  String,
}

/// State of a mounted [`Select`].
#[derive(Debug)]
pub struct SelectState {
	trigger:     NodeId,
	text:        NodeId,
	list:        NodeId,
	options:     Vec<SelectOption>,
	/// The elements of `options`, by index.
	items:       Vec<NodeId>,
	/// `items` are of other options.
	stale:       bool,
	value:       String,
	controlled:  bool,
	open:        bool,
	disabled:    bool,
	placeholder: String,
	label:       Option<String>,
	placement:   AnchorPlacement,
	/// What was typed since the last pause, in lower case.
	typed:       String,
	/// Space went down on an option, to choose it when it comes up.
	space:       bool,
}

impl Select {
	/// The value chosen in the select mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<&str> {
		let state = doc.component_state::<Self>(root)?;
		state.chosen().map(|i| state.options[i].value.as_str())
	}

	/// Whether the list of the select mounted at `root` is open.
	pub fn is_open(doc: &Document, root: NodeId) -> bool {
		doc.component_state::<Self>(root)
			.is_some_and(|state| state.open)
	}

	/// Opens or closes the list of the select mounted at `root`.
	pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
		doc.update_component::<Self, _>(root, |doc, state| state.show(doc, open));
	}

	fn placement(&self, trigger: NodeId) -> AnchorPlacement {
		AnchorPlacement {
			anchor: Anchor::Node(trigger),
			prefer: self.side,
			gap:    self.gap,
			margin: self.margin,
		}
	}
}

impl SelectState {
	fn show(&mut self, doc: &mut Document, open: bool) {
		if self.open == open {
			return;
		}
		if open {
			if self.disabled || !overlay::open(doc, self.list, self.trigger, self.placement, SIZING) {
				return;
			}
			self.focus_chosen(doc);
		} else {
			overlay::close(doc, self.list);
			self.typed.clear();
			self.space = false;
		}
		self.open = open;
	}

	/// The index of the chosen option.
	fn chosen(&self) -> Option<usize> {
		self
			.options
			.iter()
			.position(|option| option.value == self.value)
	}

	/// The index of the option `node` is or is in.
	fn index_of(&self, doc: &Document, node: NodeId) -> Option<usize> {
		doc.inclusive_ancestors(node)
			.take_while(|&n| n != self.list)
			.find_map(|n| self.items.iter().position(|&item| item == n))
	}

	/// The index of the current option.
	fn current(&self, doc: &Document) -> Option<usize> {
		doc.focused().and_then(|node| self.index_of(doc, node))
	}

	/// The enabled option nearest to `at`, forward or backward first.
	fn enabled_near(&self, at: usize, forward: bool) -> Option<usize> {
		let len = self.options.len();
		let at = at.min(len.checked_sub(1)?);
		let enabled = |i: &usize| !self.options[*i].disabled;
		if forward {
			(at..len)
				.find(enabled)
				.or_else(|| (0..at).rev().find(enabled))
		} else {
			(0..=at)
				.rev()
				.find(enabled)
				.or_else(|| (at + 1..len).find(enabled))
		}
	}

	/// Makes the chosen option current, else the first that can be chosen, and
	/// shows it once the list is laid out.
	fn focus_chosen(&self, doc: &mut Document) {
		let current = self.enabled_near(self.chosen().unwrap_or(0), true);
		let node = current.map_or(self.list, |i| self.items[i]);
		doc.focus(node);
		doc.after_layout(node, move |doc| doc.scroll_into_view(node, ScrollBlock::Nearest));
	}

	/// The next option from `current` whose label starts with what was typed.
	/// One letter typed again and again goes through its options.
	fn search(&self, current: Option<usize>) -> Option<usize> {
		let first = self.typed.chars().next()?;
		let (prefix, start) = if self.typed.chars().all(|c| c == first) {
			(&self.typed[..first.len_utf8()], current.map_or(0, |i| i + 1))
		} else {
			(self.typed.as_str(), current.unwrap_or(0))
		};
		let len = self.options.len();
		(0..len).map(|i| (start + i) % len).find(|&i| {
			let option = &self.options[i];
			!option.disabled && option.label.to_lowercase().starts_with(prefix)
		})
	}
}

/// Adds `typed` to the search; returns the option it finds.
fn search(doc: &mut Document, root: NodeId, typed: char) -> Option<usize> {
	doc.debounce(root, TYPING_PAUSE, move |doc| {
		doc.update_component::<Select, _>(root, |_, state| state.typed.clear());
	});
	doc.update_component::<Select, _>(root, |doc, state| {
		state.typed.extend(typed.to_lowercase());
		state.search(state.current(doc))
	})?
}

/// Makes option `index` current.
fn focus_option(doc: &mut Document, root: NodeId, index: usize) {
	if let Some(state) = doc.component_state::<Select>(root) {
		let node = state.items[index];
		doc.focus(node);
		doc.scroll_into_view(node, ScrollBlock::Nearest);
	}
}

/// Chooses option `index` and closes the list.
fn choose(doc: &mut Document, root: NodeId, index: usize) {
	let changed = doc.update_component::<Select, _>(root, |doc, state| {
		let option = &state.options[index];
		if option.disabled {
			return None;
		}
		let value = (option.value != state.value).then(|| option.value.clone());
		if let Some(value) = &value
			&& !state.controlled
		{
			state.value.clone_from(value);
		}
		state.show(doc, false);
		value
	});
	if let Some(Some(value)) = changed {
		doc.emit(root, SelectChange { target: root, value });
	}
}

const fn plain(ev: &Event) -> bool {
	!ev.mods.primary && !ev.mods.secondary && !ev.mods.alt
}

/// A key on the closed select's trigger. Enter and Space click it.
fn trigger_key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	if Select::is_open(doc, root) || !plain(ev) {
		return;
	}
	let typed = match ev.key {
		Some(Key::Down | Key::Up) => None,
		Some(Key::Char(c)) => Some(c),
		_ => return,
	};
	ev.prevent();
	ev.stop();
	Select::set_open(doc, root, true);
	if let Some(c) = typed
		&& let Some(index) = search(doc, root, c)
	{
		focus_option(doc, root, index);
	}
}

/// A key in the open list.
fn list_key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(state) = doc
		.component_state::<Select>(root)
		.filter(|state| state.open)
	else {
		return;
	};
	if !plain(ev) {
		return;
	}
	let Some(key) = ev.key else {
		return;
	};
	let current = state.current(doc);
	let at = current.unwrap_or(0);
	let next = match key {
		Key::Down => state.enabled_near(at + usize::from(current.is_some()), true),
		Key::Up => state.enabled_near(at.saturating_sub(1), false),
		Key::PageDown => state.enabled_near(at + PAGE, true),
		Key::PageUp => state.enabled_near(at.saturating_sub(PAGE), false),
		Key::Home => state.enabled_near(0, true),
		Key::End => state.enabled_near(usize::MAX, false),
		// Focus goes back to the trigger, and Tab goes on from there.
		Key::Tab => return Select::set_open(doc, root, false),
		// Held down, the Enter that opened the list must not choose.
		Key::Enter => {
			if let Some(index) = current.filter(|_| !ev.repeat) {
				choose(doc, root, index);
			}
			None
		},
		// Chosen on release: the trigger gets focus back, and a button takes
		// the release of Space for a click.
		Key::Space if state.typed.is_empty() => {
			doc.update_component::<Select, _>(root, |_, state| state.space = true);
			None
		},
		Key::Space => search(doc, root, ' '),
		Key::Char(c) => search(doc, root, c),
		_ => return,
	};
	ev.prevent();
	ev.stop();
	if let Some(index) = next {
		focus_option(doc, root, index);
	}
}

fn list_key_up(doc: &mut Document, root: NodeId, ev: &mut Event) {
	if ev.key != Some(Key::Space) {
		return;
	}
	let pressed = doc.update_component::<Select, _>(root, |doc, state| {
		if std::mem::take(&mut state.space) {
			state.current(doc)
		} else {
			None
		}
	});
	if let Some(Some(index)) = pressed {
		ev.prevent();
		ev.stop();
		choose(doc, root, index);
	}
}

/// The option of an open list a pointer event is on.
fn option_at(doc: &Document, root: NodeId, ev: &Event) -> Option<usize> {
	doc.component_state::<Select>(root)
		.filter(|state| state.open)
		.and_then(|state| state.index_of(doc, ev.target))
}

impl RetainedComponent for Select {
	type Action = SelectChange;
	type Props<'a> = Self;
	type State = SelectState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-select", &sheet!("../styles/select.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, SelectState) {
		let placement_of = |trigger| props.placement(trigger);
		let root = doc.create(Tag::Div);
		let [trigger, text, list] = [Tag::Button, Tag::Span, Tag::Div].map(|tag| doc.create(tag));
		doc.set_attr(trigger, "part", "trigger");
		doc.set_attr(trigger, "role", "combobox");
		doc.set_attr(trigger, "aria-haspopup", "listbox");
		doc.set_attr(text, "part", "value");
		doc.set_attr(list, "part", "list");
		doc.set_attr(list, "role", "listbox");
		doc.set_attr(list, "tabindex", "-1");
		doc.set_attr(list, "data-state", "closed");
		doc.set_attr(list, "hidden", true);
		doc.append(trigger, text);
		doc.append(root, trigger);
		doc.append(root, list);
		doc.append(parent, root);

		crate::ignore_clicks_when_disabled(doc, trigger);
		doc.on(trigger, EventKind::Click, move |doc, _| {
			let open = Select::is_open(doc, root);
			Select::set_open(doc, root, !open);
		});
		doc.on(trigger, EventKind::KeyDown, move |doc, ev| trigger_key(doc, root, ev));
		doc.on(list, EventKind::KeyDown, move |doc, ev| list_key(doc, root, ev));
		doc.on(list, EventKind::KeyUp, move |doc, ev| list_key_up(doc, root, ev));
		doc.on(list, EventKind::Click, move |doc, ev| {
			if let Some(index) = option_at(doc, root, ev) {
				choose(doc, root, index);
			}
		});
		// Moves only: a list scrolled by the keyboard under a resting pointer
		// keeps its current option.
		doc.on(list, EventKind::PointerMove, move |doc, ev| {
			if let Some(index) = option_at(doc, root, ev)
				&& let Some(state) = doc.component_state::<Select>(root)
				&& !state.options[index].disabled
			{
				doc.focus(state.items[index]);
			}
		});
		doc.on_layer_dismiss(list, move |doc| Select::set_open(doc, root, false));

		let placement = placement_of(trigger);
		(root, SelectState {
			trigger,
			text,
			list,
			options: props.options,
			items: Vec::new(),
			stale: true,
			controlled: props.value.is_some(),
			value: props.value.unwrap_or(props.default_value),
			open: false,
			disabled: props.disabled,
			placeholder: props.placeholder,
			label: props.label,
			placement,
			typed: String::new(),
			space: false,
		})
	}

	fn slot(_: &Document, _: NodeId, state: &SelectState) -> NodeId {
		state.trigger
	}

	fn patch(doc: &mut Document, _: NodeId, state: &mut SelectState, props: Self) {
		state.placement = props.placement(state.trigger);
		if state.options != props.options {
			state.options = props.options;
			state.stale = true;
		}
		state.controlled = props.value.is_some();
		if let Some(value) = props.value {
			state.value = value;
		}
		state.disabled = props.disabled;
		state.placeholder = props.placeholder;
		state.label = props.label;
		if state.disabled {
			state.show(doc, false);
		} else if state.open {
			doc.set_layer_anchor_sizing(state.list, Some(state.placement), SIZING);
		}
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut SelectState) {
		if std::mem::take(&mut state.stale) {
			for item in state.items.drain(..) {
				doc.remove(item);
			}
			for option in &state.options {
				let item = doc.create(Tag::Div);
				doc.set_attr(item, "part", "option");
				doc.set_attr(item, "role", "option");
				doc.set_attr(item, "tabindex", "-1");
				if option.disabled {
					doc.set_attr(item, "aria-disabled", "true");
				}
				doc.append_text(item, &option.label);
				doc.append(state.list, item);
				state.items.push(item);
			}
			if state.open {
				state.focus_chosen(doc);
			}
		}

		let chosen = state.chosen();
		for (i, &item) in state.items.iter().enumerate() {
			let on = chosen == Some(i);
			doc.set_attr(item, "aria-selected", crate::aria(on));
			doc.set_attr(item, "data-state", if on { "checked" } else { "unchecked" });
		}
		let text = chosen.map_or(&state.placeholder, |i| &state.options[i].label);
		doc.set_text(state.text, text);

		let trigger = state.trigger;
		doc.set_attr(trigger, "data-placeholder", chosen.is_none());
		doc.set_attr(trigger, "data-state", if state.open { "open" } else { "closed" });
		doc.set_attr(trigger, "aria-expanded", crate::aria(state.open));
		doc.set_attr(trigger, "disabled", state.disabled);
		crate::set_label(doc, trigger, state.label.as_deref());
		crate::set_label(doc, state.list, state.label.as_deref());
	}
}
