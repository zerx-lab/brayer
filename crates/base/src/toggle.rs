//! Buttons that stay pressed, alone or in a group, without a look.

use stencil_ui::{Document, Event, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::group::{self, Member, Members};

/// `<button aria-pressed>` holding the caller's children. `data-state` is `on`
/// or `off`.
///
/// Anywhere under a [`ToggleGroup`] the group keeps its state, by
/// [`Toggle::value`], and `pressed` and `default_pressed` are not read.
#[derive(Clone, Debug, Props)]
pub struct Toggle {
	/// Controls the state.
	pressed:         Option<bool>,
	/// The first state of an uncontrolled toggle.
	default_pressed: bool,
	/// Identifies it in its group.
	#[prop(into)]
	value:           String,
	/// Ignores clicks and leaves the Tab order.
	disabled:        bool,
	/// Accessible name, for a toggle whose content is not text.
	#[prop(into)]
	label:           Option<String>,
}

/// The user pressed or released a [`Toggle`] outside a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleChange {
	/// The toggle.
	pub target:  NodeId,
	/// The state asked for.
	pub pressed: bool,
}

/// State of a mounted [`Toggle`].
#[derive(Debug)]
pub struct ToggleState {
	pressed: bool,
	props:   Toggle,
}

/// `<div role="group">` around [`Toggle`]s: one is on, or any number with
/// [`ToggleGroup::multiple`]. It is one Tab stop; arrow keys, Home and End move
/// between them.
#[derive(Clone, Debug, Props)]
pub struct ToggleGroup {
	/// Controls the values that are on.
	value:         Option<Vec<String>>,
	/// The first values of an uncontrolled group.
	default_value: Vec<String>,
	/// Lets more than one be on.
	multiple:      bool,
	/// Disables every toggle.
	disabled:      bool,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user pressed or released a [`Toggle`] of a [`ToggleGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleGroupChange {
	/// The group.
	pub target: NodeId,
	/// The values asked to be on.
	pub value:  Vec<String>,
}

/// State of a mounted [`ToggleGroup`].
#[derive(Debug)]
pub struct ToggleGroupState {
	members:    Members,
	/// The toggle that had focus last, where Tab comes back to.
	last:       Option<NodeId>,
	value:      Vec<String>,
	controlled: bool,
	multiple:   bool,
	disabled:   bool,
	label:      Option<String>,
}

impl Toggle {
	/// Whether the toggle mounted at `root` is on.
	pub fn is_pressed(doc: &Document, root: NodeId) -> bool {
		let Some(state) = doc.component_state::<Self>(root) else {
			return false;
		};
		match group::of::<ToggleGroup>(doc, root) {
			Some(group) => ToggleGroup::value_of(doc, group).contains(&state.props.value),
			None => state.pressed,
		}
	}
}

impl ToggleGroup {
	/// The values that are on in the group mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> &[String] {
		doc.component_state::<Self>(root)
			.map_or(&[], |state| &state.value)
	}
}

fn flip(doc: &mut Document, root: NodeId) {
	let pressed = !Toggle::is_pressed(doc, root);
	if let Some(group) = group::of::<ToggleGroup>(doc, root) {
		let Some(state) = doc.component_state::<Toggle>(root) else {
			return;
		};
		let value = state.props.value.clone();
		return flip_in_group(doc, group, value, pressed);
	}
	doc.update_component::<Toggle, _>(root, |_, state| {
		if state.props.pressed.is_none() {
			state.pressed = pressed;
		}
	});
	doc.emit(root, ToggleChange { target: root, pressed });
}

fn flip_in_group(doc: &mut Document, group: NodeId, toggled: String, pressed: bool) {
	let value = doc.update_component::<ToggleGroup, _>(group, |_, state| {
		let mut value = if state.multiple {
			state.value.clone()
		} else {
			Vec::new()
		};
		value.retain(|on| *on != toggled);
		if pressed {
			value.push(toggled);
		}
		if !state.controlled {
			state.value.clone_from(&value);
		}
		value
	});
	if let Some(value) = value {
		doc.emit(group, ToggleGroupChange { target: group, value });
	}
}

fn key(doc: &mut Document, group: NodeId, ev: &mut Event) {
	let next = group::plain_key(ev).and_then(|key| {
		let state = doc.component_state::<ToggleGroup>(group)?;
		state.members.step(doc, key).map(|member| member.node)
	});
	if let Some(next) = next {
		ev.prevent();
		ev.stop();
		doc.focus(next);
		doc.update_component::<ToggleGroup, _>(group, |_, state| state.last = Some(next));
	}
}

impl RetainedComponent for ToggleGroup {
	type Action = ToggleGroupChange;
	type Props<'a> = Self;
	type State = ToggleGroupState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ToggleGroupState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "group");
		doc.append(parent, root);
		doc.on(root, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		(root, ToggleGroupState {
			members:    Members::default(),
			last:       None,
			controlled: props.value.is_some(),
			value:      props.value.unwrap_or(props.default_value),
			multiple:   props.multiple,
			disabled:   props.disabled,
			label:      props.label,
		})
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut ToggleGroupState, props: Self) {
		state.controlled = props.value.is_some();
		if let Some(value) = props.value {
			state.value = value;
		}
		state.multiple = props.multiple;
		state.disabled = props.disabled;
		state.label = props.label;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut ToggleGroupState) {
		crate::set_label(doc, root, state.label.as_deref());
		let stop = state.members.tab_stop(|member| match state.last {
			Some(last) => member.node == last,
			None => state.value.contains(&member.value),
		});
		for Member { node, value, disabled } in state.members.iter() {
			show(doc, *node, state.value.contains(value), *disabled || state.disabled);
			doc.set_attr(*node, "tabindex", if stop == Some(*node) { "0" } else { "-1" });
		}
	}
}

fn show(doc: &mut Document, toggle: NodeId, pressed: bool, disabled: bool) {
	doc.set_attr(toggle, "aria-pressed", crate::aria(pressed));
	doc.set_attr(toggle, "data-state", if pressed { "on" } else { "off" });
	doc.set_attr(toggle, "disabled", disabled);
}

impl RetainedComponent for Toggle {
	type Action = ToggleChange;
	type Props<'a> = Self;
	type State = ToggleState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-toggle", &crate::button::RESET));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ToggleState) {
		let root = doc.create(Tag::Button);
		doc.append(parent, root);
		crate::ignore_clicks_when_disabled(doc, root);
		doc.on(root, EventKind::Click, move |doc, _| flip(doc, root));
		(root, ToggleState { pressed: props.pressed.unwrap_or(props.default_pressed), props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut ToggleState, props: Self) {
		state.pressed = props.pressed.unwrap_or(state.pressed);
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut ToggleState) {
		let Toggle { value, disabled, label, .. } = &state.props;
		crate::set_label(doc, root, label.as_deref());
		if let Some(group) = group::of::<ToggleGroup>(doc, root) {
			let member = Member { node: root, value: value.clone(), disabled: *disabled };
			doc.update_component::<ToggleGroup, _>(group, |doc, state| {
				state.members.set(doc, group, member);
			});
		} else {
			show(doc, root, state.pressed, *disabled);
		}
	}
}
