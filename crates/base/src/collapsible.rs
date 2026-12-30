//! Content that opens under its heading, alone or in a set, without a look.

use std::convert::Infallible;

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, Sheet, Tag, sheet,
};

use crate::{
	group::{self, Member, Members},
	overlay::LEAVING,
};

/// Keeps what is `hidden` out of the page whatever `display` the app gives it.
pub const HIDDEN: Sheet = sheet!("../styles/hidden.css");

/// `<div>` around a [`CollapsibleTrigger`] and a [`CollapsiblePanel`], anywhere
/// under it. `data-state` is `open` or `closed` on all three.
///
/// Anywhere under an [`Accordion`] that keeps its state, by
/// [`Collapsible::value`], and `open` and `default_open` are not read.
#[derive(Clone, Debug, Props)]
pub struct Collapsible {
	/// Controls whether it is open.
	open:         Option<bool>,
	/// The first state of an uncontrolled one.
	default_open: bool,
	/// Identifies it in its accordion.
	#[prop(into)]
	value:        String,
	/// Its trigger ignores clicks and leaves the Tab order.
	disabled:     bool,
}

/// The user opened or closed a [`Collapsible`] outside an accordion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollapsibleChange {
	/// The collapsible.
	pub target: NodeId,
	/// The state asked for.
	pub open:   bool,
}

/// `<button>` holding the caller's children, which opens and closes the
/// [`Collapsible`] around it.
#[derive(Clone, Debug, Props)]
pub struct CollapsibleTrigger {
	/// Accessible name, for a trigger whose content is not text.
	#[prop(into)]
	label: Option<String>,
}

/// `<div>` holding the caller's children, shown while the [`Collapsible`]
/// around it is open. It stays mounted, and leaves with the transitions its
/// closed state starts.
#[derive(Clone, Debug, Props)]
pub struct CollapsiblePanel {
	/// Accessible name; it is a region of the page with one.
	#[prop(into)]
	label: Option<String>,
}

/// `<div>` around [`Collapsible`]s, one open at a time or any number with
/// [`Accordion::multiple`]. Up, Down, Home and End move between the triggers.
#[derive(Clone, Debug, Props)]
pub struct Accordion {
	/// Controls the values that are open.
	value:         Option<Vec<String>>,
	/// The first values of an uncontrolled accordion.
	default_value: Vec<String>,
	/// Lets more than one be open.
	multiple:      bool,
	/// Disables every trigger.
	disabled:      bool,
}

/// The user opened or closed a [`Collapsible`] of an [`Accordion`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionChange {
	/// The accordion.
	pub target: NodeId,
	/// The values asked to be open.
	pub value:  Vec<String>,
}

/// The elements of a [`Collapsible`], as they mount.
#[derive(Clone, Copy, Debug)]
struct Parts {
	root:    NodeId,
	trigger: Option<NodeId>,
	panel:   Option<NodeId>,
}

/// State of a mounted [`Collapsible`].
#[derive(Debug)]
pub struct CollapsibleState {
	parts: Parts,
	open:  bool,
	props: Collapsible,
}

/// State of a mounted [`Accordion`].
#[derive(Debug)]
pub struct AccordionState {
	/// Its triggers.
	members:    Members,
	items:      Vec<(Parts, Collapsible)>,
	value:      Vec<String>,
	controlled: bool,
	multiple:   bool,
	disabled:   bool,
}

impl Collapsible {
	/// Whether the collapsible mounted at `root` is open.
	pub fn is_open(doc: &Document, root: NodeId) -> bool {
		let Some(state) = doc.component_state::<Self>(root) else {
			return false;
		};
		match group::of::<Accordion>(doc, root) {
			Some(accordion) => Accordion::value_of(doc, accordion).contains(&state.props.value),
			None => state.open,
		}
	}
}

impl Accordion {
	/// The values that are open in the accordion mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> &[String] {
		doc.component_state::<Self>(root)
			.map_or(&[], |state| &state.value)
	}
}

impl Parts {
	fn show(self, doc: &mut Document, open: bool, disabled: bool) {
		let data = if open { "open" } else { "closed" };
		doc.set_attr(self.root, "data-state", data);
		if let Some(trigger) = self.trigger {
			doc.set_attr(trigger, "aria-expanded", crate::aria(open));
			doc.set_attr(trigger, "data-state", data);
			doc.set_attr(trigger, "disabled", disabled);
		}
		let Some(panel) = self.panel else {
			return;
		};
		let was = doc
			.attr(panel, "data-state")
			.and_then(|value| value.text())
			.map(|text| text == "open");
		if was == Some(open) {
			return;
		}
		doc.set_attr(panel, "data-state", data);
		if open {
			doc.cancel_exit(panel);
			doc.remove_attr(panel, "hidden");
		} else if was.is_none() {
			doc.set_attr(panel, "hidden", true);
		} else {
			doc.exit_then(panel, LEAVING, move |doc| doc.set_attr(panel, "hidden", true));
		}
	}
}

fn flip(doc: &mut Document, root: NodeId) {
	let open = !Collapsible::is_open(doc, root);
	if let Some(accordion) = group::of::<Accordion>(doc, root) {
		let Some(state) = doc.component_state::<Collapsible>(root) else {
			return;
		};
		let value = state.props.value.clone();
		return flip_in_accordion(doc, accordion, value, open);
	}
	doc.update_component::<Collapsible, _>(root, |_, state| {
		if state.props.open.is_none() {
			state.open = open;
		}
	});
	doc.emit(root, CollapsibleChange { target: root, open });
}

fn flip_in_accordion(doc: &mut Document, accordion: NodeId, flipped: String, open: bool) {
	let value = doc.update_component::<Accordion, _>(accordion, |_, state| {
		let mut value = if state.multiple {
			state.value.clone()
		} else {
			Vec::new()
		};
		value.retain(|other| *other != flipped);
		if open {
			value.push(flipped);
		}
		if !state.controlled {
			state.value.clone_from(&value);
		}
		value
	});
	if let Some(value) = value {
		doc.emit(accordion, AccordionChange { target: accordion, value });
	}
}

fn key(doc: &mut Document, accordion: NodeId, ev: &mut Event) {
	let next = group::plain_key(ev)
		.filter(|key| !matches!(key, Key::Left | Key::Right))
		.and_then(|key| {
			let state = doc.component_state::<Accordion>(accordion)?;
			state.members.step(doc, key).map(|member| member.node)
		});
	if let Some(next) = next {
		ev.prevent();
		ev.stop();
		doc.focus(next);
	}
}

impl RetainedComponent for Accordion {
	type Action = AccordionChange;
	type Props<'a> = Self;
	type State = AccordionState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, AccordionState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		doc.on(root, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		(root, AccordionState {
			members:    Members::default(),
			items:      Vec::new(),
			controlled: props.value.is_some(),
			value:      props.value.unwrap_or(props.default_value),
			multiple:   props.multiple,
			disabled:   props.disabled,
		})
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut AccordionState, props: Self) {
		state.controlled = props.value.is_some();
		if let Some(value) = props.value {
			state.value = value;
		}
		state.multiple = props.multiple;
		state.disabled = props.disabled;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut AccordionState) {
		for (parts, item) in &state.items {
			parts.show(doc, state.value.contains(&item.value), item.disabled || state.disabled);
		}
	}
}

impl RetainedComponent for Collapsible {
	type Action = CollapsibleChange;
	type Props<'a> = Self;
	type State = CollapsibleState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, CollapsibleState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let parts = Parts { root, trigger: None, panel: None };
		(root, CollapsibleState { parts, open: props.open.unwrap_or(props.default_open), props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut CollapsibleState, props: Self) {
		state.open = props.open.unwrap_or(state.open);
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut CollapsibleState) {
		let CollapsibleState { parts, open, props } = state;
		let Some(accordion) = group::of::<Accordion>(doc, root) else {
			return parts.show(doc, *open, props.disabled);
		};
		doc.update_component::<Accordion, _>(accordion, |doc, state| {
			state
				.items
				.retain(|(old, _)| old.root != root && doc.is_attached(old.root));
			state.items.push((*parts, props.clone()));
			if let Some(node) = parts.trigger {
				let disabled = props.disabled || state.disabled;
				let member = Member { node, value: props.value.clone(), disabled };
				state.members.set(doc, accordion, member);
			}
		});
	}
}

fn owner(doc: &Document, part: NodeId) -> NodeId {
	group::of::<Collapsible>(doc, part).expect("a collapsible's part needs one around it")
}

impl RetainedComponent for CollapsibleTrigger {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-collapsible-trigger", &crate::button::RESET));

	/// # Panics
	/// Outside a [`Collapsible`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::Button);
		doc.append(parent, root);
		let owner = owner(doc, root);
		crate::ignore_clicks_when_disabled(doc, root);
		doc.on(root, EventKind::Click, move |doc, _| flip(doc, owner));
		doc.update_component::<Collapsible, _>(owner, |_, state| state.parts.trigger = Some(root));
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
	}
}

impl RetainedComponent for CollapsiblePanel {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-collapsible-panel", &HIDDEN));

	/// # Panics
	/// Outside a [`Collapsible`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let owner = owner(doc, root);
		doc.update_component::<Collapsible, _>(owner, |_, state| state.parts.panel = Some(root));
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
		if state.label.is_some() {
			doc.set_attr(root, "role", "region");
		} else {
			doc.remove_attr(root, "role");
		}
	}
}
