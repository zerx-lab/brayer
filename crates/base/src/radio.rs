//! One choice of several that all show, without a look.

use stencil_ui::{Document, Event, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::group::{self, Member, Members};

/// `<button role="radio"><span part="indicator"></span></button>`; children,
/// such as its text, follow the indicator. `data-state` is `checked` or
/// `unchecked` on both.
///
/// Mount it anywhere under a [`RadioGroup`], which chooses by
/// [`Radio::value`].
#[derive(Clone, Debug, Props)]
pub struct Radio {
	/// Identifies it in its group.
	#[prop(into)]
	value:    String,
	/// Ignores clicks, and arrow keys pass it.
	disabled: bool,
	/// Accessible name, for a radio without text.
	#[prop(into)]
	label:    Option<String>,
}

/// State of a mounted [`Radio`].
#[derive(Debug)]
pub struct RadioState {
	indicator: NodeId,
	props:     Radio,
}

/// `<div role="radiogroup">` around [`Radio`]s. Tab stops at the chosen one;
/// arrow keys, Home and End choose another.
#[derive(Clone, Debug, Props)]
pub struct RadioGroup {
	/// Controls the chosen value; one no radio has, such as `""`, chooses
	/// nothing.
	#[prop(into)]
	value:         Option<String>,
	/// The first value of an uncontrolled group.
	#[prop(into)]
	default_value: String,
	/// Disables every radio.
	disabled:      bool,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user chose another [`Radio`] of a [`RadioGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupChange {
	/// The group.
	pub target: NodeId,
	/// The chosen radio's value.
	pub value:  String,
}

/// State of a mounted [`RadioGroup`].
#[derive(Debug)]
pub struct RadioGroupState {
	members:    Members,
	value:      String,
	controlled: bool,
	disabled:   bool,
	label:      Option<String>,
}

impl RadioGroup {
	/// The value of the group mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<&str> {
		doc.component_state::<Self>(root)
			.map(|state| state.value.as_str())
	}
}

fn choose(doc: &mut Document, group: NodeId, value: &str) {
	let changed = doc.update_component::<RadioGroup, _>(group, |_, state| {
		let changed = state.value != value;
		if changed && !state.controlled {
			value.clone_into(&mut state.value);
		}
		changed
	});
	if changed == Some(true) {
		doc.emit(group, RadioGroupChange { target: group, value: value.to_owned() });
	}
}

fn key(doc: &mut Document, group: NodeId, ev: &mut Event) {
	let next = group::plain_key(ev).and_then(|key| {
		let state = doc.component_state::<RadioGroup>(group)?;
		state.members.step(doc, key).cloned()
	});
	if let Some(next) = next {
		ev.prevent();
		ev.stop();
		doc.focus(next.node);
		choose(doc, group, &next.value);
	}
}

impl RetainedComponent for RadioGroup {
	type Action = RadioGroupChange;
	type Props<'a> = Self;
	type State = RadioGroupState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, RadioGroupState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "radiogroup");
		doc.append(parent, root);
		doc.on(root, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		(root, RadioGroupState {
			members:    Members::default(),
			controlled: props.value.is_some(),
			value:      props.value.unwrap_or(props.default_value),
			disabled:   props.disabled,
			label:      props.label,
		})
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut RadioGroupState, props: Self) {
		state.controlled = props.value.is_some();
		if let Some(value) = props.value {
			state.value = value;
		}
		state.disabled = props.disabled;
		state.label = props.label;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut RadioGroupState) {
		crate::set_label(doc, root, state.label.as_deref());
		doc.set_attr(root, "aria-disabled", crate::aria(state.disabled));
		let stop = state.members.tab_stop(|member| member.value == state.value);
		for Member { node, value, disabled } in state.members.iter() {
			let on = *value == state.value;
			let data = if on { "checked" } else { "unchecked" };
			doc.set_attr(*node, "aria-checked", crate::aria(on));
			doc.set_attr(*node, "data-state", data);
			let indicator = doc.children(*node)[0];
			doc.set_attr(indicator, "data-state", data);
			doc.set_attr(*node, "tabindex", if stop == Some(*node) { "0" } else { "-1" });
			doc.set_attr(*node, "disabled", *disabled || state.disabled);
		}
	}
}

impl RetainedComponent for Radio {
	type Action = std::convert::Infallible;
	type Props<'a> = Self;
	type State = RadioState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-radio", &crate::button::RESET));

	/// # Panics
	/// Outside a [`RadioGroup`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, RadioState) {
		let root = doc.create(Tag::Button);
		doc.set_attr(root, "role", "radio");
		let indicator = doc.create(Tag::Span);
		doc.set_attr(indicator, "part", "indicator");
		doc.set_attr(indicator, "aria-hidden", "true");
		doc.append(root, indicator);
		doc.append(parent, root);
		let group = group::of::<RadioGroup>(doc, root).expect("a radio needs a group around it");
		crate::ignore_clicks_when_disabled(doc, root);
		doc.on(root, EventKind::Click, move |doc, _| {
			let value = doc
				.component_state::<Radio>(root)
				.map(|state| state.props.value.clone());
			if let Some(value) = value {
				choose(doc, group, &value);
			}
		});
		(root, RadioState { indicator, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut RadioState, props: Self) {
		state.props = props;
	}

	/// Its group writes the state of all its radios.
	fn render(doc: &mut Document, root: NodeId, state: &mut RadioState) {
		debug_assert_eq!(doc.children(root)[0], state.indicator);
		crate::set_label(doc, root, state.props.label.as_deref());
		let Radio { value, disabled, .. } = &state.props;
		let member = Member { node: root, value: value.clone(), disabled: *disabled };
		if let Some(group) = group::of::<RadioGroup>(doc, root) {
			doc.update_component::<RadioGroup, _>(group, |doc, state| {
				state.members.set(doc, group, member);
			});
		}
	}
}
