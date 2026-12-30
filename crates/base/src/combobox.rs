//! One of many choices, found by typing, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, ScrollBlock, Sheet, Tag,
	placement::Side,
	sheet,
	top_layer::{Anchor, AnchorPlacement},
};

use crate::{
	group::plain_key,
	overlay,
	select::{SIZING, SelectOption},
};

/// ```html
/// <div>
///   <input part="input" role="combobox">
///   <div part="list" role="listbox">
///     <div part="option" role="option"></div>
///     <div part="empty"></div>
///   </div>
///   <div part="status" role="status"></div>
/// </div>
/// ```
///
/// Typing shows the options whose label contains the text. Focus stays in the
/// input: the current option has `data-active`, and the unseen status reads it
/// out. `data-state` is `open` or `closed` on the input and the list,
/// `checked` or `unchecked` on an option.
///
/// Up and Down open the list and move, Enter chooses, Escape closes. Leaving
/// the input puts the chosen label back, or chooses nothing if it was emptied.
#[derive(Clone, Debug, Props)]
pub struct Combobox {
	/// The choices, each value once.
	options:       Vec<SelectOption>,
	/// Controls the chosen value; `""` chooses nothing.
	#[prop(into)]
	value:         Option<String>,
	/// The first value of an uncontrolled combobox.
	#[prop(into)]
	default_value: String,
	/// Shown while the input is empty.
	#[prop(into)]
	placeholder:   String,
	/// Shown in the list when no option matches.
	#[prop(into, default = "No matches".to_owned())]
	empty:         String,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
	/// Takes no input and leaves the Tab order.
	disabled:      bool,
	/// The side of the input to try first.
	#[prop(default = Side::Below)]
	side:          Side,
	/// Space between the input and the list, in px.
	#[prop(default = 4.0)]
	gap:           f32,
	/// Space kept from the window's edges, in px.
	#[prop(default = 8.0)]
	margin:        f32,
}

/// The user chose another option of a [`Combobox`], or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxChange {
	/// The combobox.
	pub target: NodeId,
	/// The chosen option's value, or `""`.
	pub value:  String,
}

/// State of a mounted [`Combobox`].
#[derive(Debug)]
pub struct ComboboxState {
	input:  NodeId,
	list:   NodeId,
	empty:  NodeId,
	status: NodeId,
	/// The elements of the options, by index.
	items:  Vec<NodeId>,
	/// `items` are of other options.
	stale:  bool,
	value:  String,
	/// What is typed, in lower case, until it is chosen or left.
	query:  Option<String>,
	/// The index of the current option.
	active: Option<usize>,
	open:   bool,
	props:  Combobox,
}

impl Combobox {
	/// The value chosen in the combobox mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<&str> {
		let state = doc.component_state::<Self>(root)?;
		state
			.chosen()
			.map(|i| state.props.options[i].value.as_str())
	}

	/// Whether the list of the combobox mounted at `root` is open.
	pub fn is_open(doc: &Document, root: NodeId) -> bool {
		doc.component_state::<Self>(root)
			.is_some_and(|state| state.open)
	}
}

impl ComboboxState {
	fn chosen(&self) -> Option<usize> {
		let options = &self.props.options;
		options.iter().position(|option| option.value == self.value)
	}

	fn matches(&self, index: usize) -> bool {
		let label = &self.props.options[index].label;
		self
			.query
			.as_ref()
			.is_none_or(|query| label.to_lowercase().contains(query))
	}

	/// Whether option `index` can become current.
	fn takes(&self, index: usize) -> bool {
		!self.props.options[index].disabled && self.matches(index)
	}

	fn show(&mut self, doc: &mut Document, open: bool) {
		if self.open == open {
			return;
		}
		if open {
			let placement = self.placement();
			if self.props.disabled || !overlay::open(doc, self.list, self.input, placement, SIZING) {
				return;
			}
		} else {
			overlay::close(doc, self.list);
		}
		self.open = open;
	}

	const fn placement(&self) -> AnchorPlacement {
		AnchorPlacement {
			anchor: Anchor::Node(self.input),
			prefer: self.props.side,
			gap:    self.props.gap,
			margin: self.props.margin,
		}
	}

	/// Makes the chosen option current, else the first that can be.
	fn start(&mut self) {
		self.active = self
			.chosen()
			.filter(|&i| self.takes(i))
			.or_else(|| (0..self.props.options.len()).find(|&i| self.takes(i)));
	}

	/// Moves the current option on, and around at the ends.
	fn step(&mut self, forward: bool) {
		let len = self.props.options.len();
		let Some(at) = self.active else {
			return self.start();
		};
		let next = (1..len)
			.map(|i| if forward { at + i } else { at + len - i } % len)
			.find(|&i| self.takes(i));
		self.active = next.or(self.active);
	}

	/// Chooses `value`; returns it if it is another.
	fn choose(&mut self, doc: &mut Document, value: String) -> Option<String> {
		self.query = None;
		self.show(doc, false);
		if value == self.value {
			return None;
		}
		if self.props.value.is_none() {
			self.value.clone_from(&value);
		}
		Some(value)
	}
}

fn choose(doc: &mut Document, root: NodeId, index: usize) {
	let changed = doc.update_component::<Combobox, _>(root, |doc, state| {
		let option = &state.props.options[index];
		if option.disabled {
			return None;
		}
		let value = option.value.clone();
		state.choose(doc, value)
	});
	report(doc, root, changed.flatten());
}

fn report(doc: &mut Document, root: NodeId, value: Option<String>) {
	if let Some(value) = value {
		doc.emit(root, ComboboxChange { target: root, value });
	}
}

fn leave(doc: &mut Document, root: NodeId) {
	let changed = doc.update_component::<Combobox, _>(root, |doc, state| {
		let value = match state.query.as_deref() {
			Some("") => String::new(),
			_ => state.value.clone(),
		};
		state.choose(doc, value)
	});
	report(doc, root, changed.flatten());
}

fn key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(state) = doc.component_state::<Combobox>(root) else {
		return;
	};
	let (open, active) = (state.open, state.active);
	match plain_key(ev) {
		Some(key @ (Key::Down | Key::Up)) => {
			doc.update_component::<Combobox, _>(root, |doc, state| {
				if open {
					state.step(key == Key::Down);
				} else {
					state.start();
					state.show(doc, true);
				}
			});
		},
		// Closed, Enter is left to the form around it.
		Some(Key::Enter) if open => {
			if let Some(index) = active.filter(|_| !ev.repeat) {
				choose(doc, root, index);
			}
		},
		_ => return,
	}
	ev.prevent();
	ev.stop();
}

/// The option a pointer event in the list is on.
fn option_at(doc: &Document, root: NodeId, ev: &Event) -> Option<usize> {
	let state = doc.component_state::<Combobox>(root)?;
	doc.inclusive_ancestors(ev.target)
		.take_while(|&node| node != state.list)
		.find_map(|node| state.items.iter().position(|&item| item == node))
		.filter(|_| state.open)
}

impl RetainedComponent for Combobox {
	type Action = ComboboxChange;
	type Props<'a> = Self;
	type State = ComboboxState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-combobox", &sheet!("../styles/combobox.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ComboboxState) {
		let root = doc.create(Tag::Div);
		let input = doc.create(Tag::Input);
		let [list, empty, status] = [Tag::Div; 3].map(|tag| doc.create(tag));
		for (node, part) in [(input, "input"), (list, "list"), (empty, "empty"), (status, "status")] {
			doc.set_attr(node, "part", part);
		}
		doc.set_attr(input, "role", "combobox");
		doc.set_attr(input, "aria-haspopup", "listbox");
		doc.set_attr(input, "autocomplete", "off");
		doc.set_attr(list, "role", "listbox");
		doc.set_attr(list, "data-state", "closed");
		doc.set_attr(list, "hidden", true);
		doc.set_attr(status, "role", "status");
		doc.append(list, empty);
		for node in [input, list, status] {
			doc.append(root, node);
		}
		doc.append(parent, root);

		doc.on(input, EventKind::Input, move |doc, _| {
			let query = doc.input_value(input).to_lowercase();
			doc.update_component::<Self, _>(root, |doc, state| {
				state.query = Some(query);
				state.active = (0..state.props.options.len()).find(|&i| state.takes(i));
				state.show(doc, true);
			});
		});
		doc.on(input, EventKind::Click, move |doc, _| {
			doc.update_component::<Self, _>(root, |doc, state| {
				if !state.open {
					state.start();
					state.show(doc, true);
				}
			});
		});
		doc.on(input, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		doc.on(input, EventKind::Blur, move |doc, _| leave(doc, root));
		// Focus stays in the input.
		doc.on(list, EventKind::PointerDown, |_, ev| ev.prevent());
		doc.on(list, EventKind::Click, move |doc, ev| {
			if let Some(index) = option_at(doc, root, ev) {
				choose(doc, root, index);
			}
		});
		doc.on(list, EventKind::PointerMove, move |doc, ev| {
			let index = option_at(doc, root, ev);
			let Some(state) = doc.component_state::<Self>(root) else {
				return;
			};
			if index.is_some_and(|i| state.takes(i)) && index != state.active {
				doc.update_component::<Self, _>(root, |_, state| state.active = index);
			}
		});
		doc.on_layer_dismiss(list, move |doc| {
			doc.update_component::<Self, _>(root, |doc, state| state.show(doc, false));
		});

		let value = props.value.as_ref().unwrap_or(&props.default_value).clone();
		(root, ComboboxState {
			input,
			list,
			empty,
			status,
			items: Vec::new(),
			stale: true,
			value,
			query: None,
			active: None,
			open: false,
			props,
		})
	}

	fn patch(doc: &mut Document, _: NodeId, state: &mut ComboboxState, props: Self) {
		if state.props.options != props.options {
			state.stale = true;
			state.active = None;
		}
		if let Some(value) = &props.value {
			state.value.clone_from(value);
		}
		state.props = props;
		if state.props.disabled {
			state.show(doc, false);
		} else if state.open {
			doc.set_layer_anchor_sizing(state.list, Some(state.placement()), SIZING);
		}
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut ComboboxState) {
		if std::mem::take(&mut state.stale) {
			for item in state.items.drain(..) {
				doc.remove(item);
			}
			for option in &state.props.options {
				let item = doc.create(Tag::Div);
				doc.set_attr(item, "part", "option");
				doc.set_attr(item, "role", "option");
				if option.disabled {
					doc.set_attr(item, "aria-disabled", "true");
				}
				doc.append_text(item, &option.label);
				doc.append(state.list, item);
				state.items.push(item);
			}
			if state.open {
				state.start();
			}
		}

		let chosen = state.chosen();
		let mut none = true;
		for (i, &item) in state.items.iter().enumerate() {
			let shown = state.matches(i);
			none &= !shown;
			doc.set_attr(item, "hidden", !shown);
			doc.set_attr(item, "data-active", state.active == Some(i));
			doc.set_attr(item, "aria-selected", crate::aria(chosen == Some(i)));
			doc.set_attr(
				item,
				"data-state",
				if chosen == Some(i) {
					"checked"
				} else {
					"unchecked"
				},
			);
		}
		doc.set_attr(state.empty, "hidden", !none);
		doc.set_text(state.empty, &state.props.empty);

		let current = state.active.filter(|_| state.open);
		if let Some(item) = current.map(|i| state.items[i]) {
			doc.after_layout(item, move |doc| doc.scroll_into_view(item, ScrollBlock::Nearest));
		}
		let options = &state.props.options;
		let status = match current {
			Some(i) => &options[i].label,
			None if state.open && none => &state.props.empty,
			None => "",
		};
		doc.set_text(state.status, status);

		let input = state.input;
		let text = chosen.map_or("", |i| &options[i].label);
		if state.query.is_none() && doc.input_value(input) != text {
			doc.set_input_value(input, text);
		}
		doc.set_attr(input, "placeholder", state.props.placeholder.clone());
		doc.set_attr(input, "disabled", state.props.disabled);
		doc.set_attr(input, "aria-expanded", crate::aria(state.open));
		doc.set_attr(input, "data-state", if state.open { "open" } else { "closed" });
		crate::set_label(doc, input, state.props.label.as_deref());
		crate::set_label(doc, state.list, state.props.label.as_deref());
	}
}
