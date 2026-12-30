//! Panels that take turns, without a look.

use std::convert::Infallible;

use stencil_ui::{Document, Event, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::group::{self, Member, Members};

/// `<div>` around a [`TabList`] of [`Tab`]s and their [`TabPanel`]s, matched by
/// value. Without a value the first tab is chosen.
///
/// The tabs are one Tab stop. Arrow keys, Home and End choose another, or with
/// [`Tabs::manual`] only move to it, and Enter or Space chooses.
#[derive(Clone, Debug, Props)]
pub struct Tabs {
	/// Controls the chosen value.
	#[prop(into)]
	value:         Option<String>,
	/// The first value of uncontrolled tabs.
	#[prop(into)]
	default_value: String,
	/// Lets arrow keys move without choosing, for panels that are slow to show.
	manual:        bool,
}

/// The user chose another [`Tab`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsChange {
	/// The [`Tabs`].
	pub target: NodeId,
	/// The chosen tab's value.
	pub value:  String,
}

/// `<div role="tablist">` around [`Tab`]s.
#[derive(Clone, Debug, Props)]
pub struct TabList {
	/// Accessible name.
	#[prop(into)]
	label:    Option<String>,
	/// Tells assistive technology that the tabs are stacked.
	vertical: bool,
}

/// `<button role="tab">` holding the caller's children. `data-state` is
/// `active` or `inactive`.
#[derive(Clone, Debug, Props)]
pub struct Tab {
	/// Matches it with its panel.
	#[prop(into)]
	value:    String,
	/// Ignores clicks, and arrow keys pass it.
	disabled: bool,
	/// Accessible name, for a tab whose content is not text.
	#[prop(into)]
	label:    Option<String>,
}

/// `<div role="tabpanel">` holding the caller's children, `hidden` while its
/// tab is not chosen. `data-state` is `active` or `inactive`.
#[derive(Clone, Debug, Props)]
pub struct TabPanel {
	/// Matches it with its tab.
	#[prop(into)]
	value: String,
	/// Accessible name.
	#[prop(into)]
	label: Option<String>,
}

/// State of mounted [`Tabs`].
#[derive(Debug)]
pub struct TabsState {
	members:    Members,
	panels:     Vec<(NodeId, String)>,
	/// The tab arrow keys moved to without choosing it.
	moved:      Option<NodeId>,
	value:      String,
	controlled: bool,
	manual:     bool,
}

impl Tabs {
	/// The value chosen in the tabs mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<&str> {
		doc.component_state::<Self>(root)
			.map(|state| state.value.as_str())
	}
}

fn choose(doc: &mut Document, tabs: NodeId, value: &str) {
	let changed = doc.update_component::<Tabs, _>(tabs, |_, state| {
		state.moved = None;
		let changed = state.value != value;
		if changed && !state.controlled {
			value.clone_into(&mut state.value);
		}
		changed
	});
	if changed == Some(true) {
		doc.emit(tabs, TabsChange { target: tabs, value: value.to_owned() });
	}
}

fn key(doc: &mut Document, tabs: NodeId, ev: &mut Event) {
	let next = group::plain_key(ev).and_then(|key| {
		let state = doc.component_state::<Tabs>(tabs)?;
		Some((state.members.step(doc, key)?.clone(), state.manual))
	});
	let Some((next, manual)) = next else {
		return;
	};
	ev.prevent();
	ev.stop();
	doc.focus(next.node);
	if manual {
		doc.update_component::<Tabs, _>(tabs, |_, state| state.moved = Some(next.node));
	} else {
		choose(doc, tabs, &next.value);
	}
}

impl RetainedComponent for Tabs {
	type Action = TabsChange;
	type Props<'a> = Self;
	type State = TabsState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, TabsState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		doc.on(root, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		(root, TabsState {
			members:    Members::default(),
			panels:     Vec::new(),
			moved:      None,
			controlled: props.value.is_some(),
			value:      props.value.unwrap_or(props.default_value),
			manual:     props.manual,
		})
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut TabsState, props: Self) {
		state.controlled = props.value.is_some();
		if let Some(value) = props.value {
			state.value = value;
		}
		state.manual = props.manual;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut TabsState) {
		let stop = state.members.tab_stop(|member| match state.moved {
			Some(moved) => member.node == moved,
			None => member.value == state.value,
		});
		let data = |on| if on { "active" } else { "inactive" };
		for Member { node, value, disabled } in state.members.iter() {
			let on = *value == state.value;
			doc.set_attr(*node, "aria-selected", crate::aria(on));
			doc.set_attr(*node, "data-state", data(on));
			doc.set_attr(*node, "tabindex", if stop == Some(*node) { "0" } else { "-1" });
			doc.set_attr(*node, "disabled", *disabled);
		}
		for (panel, value) in &state.panels {
			let on = *value == state.value;
			doc.set_attr(*panel, "data-state", data(on));
			doc.set_attr(*panel, "hidden", !on);
		}
	}
}

fn owner(doc: &Document, part: NodeId) -> NodeId {
	group::of::<Tabs>(doc, part).expect("a tab and its panel need tabs around them")
}

impl RetainedComponent for TabList {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "tablist");
		doc.append(parent, root);
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
		let orientation = if state.vertical {
			"vertical"
		} else {
			"horizontal"
		};
		doc.set_attr(root, "aria-orientation", orientation);
	}
}

impl RetainedComponent for Tab {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-tab", &crate::button::RESET));

	/// # Panics
	/// Outside [`Tabs`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::Button);
		doc.set_attr(root, "role", "tab");
		doc.append(parent, root);
		let owner = owner(doc, root);
		crate::ignore_clicks_when_disabled(doc, root);
		doc.on(root, EventKind::Click, move |doc, _| {
			if let Some(value) = doc
				.component_state::<Self>(root)
				.map(|tab| tab.value.clone())
			{
				choose(doc, owner, &value);
			}
		});
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
		let tabs = owner(doc, root);
		let member =
			Member { node: root, value: state.value.clone(), disabled: state.disabled };
		doc.update_component::<Tabs, _>(tabs, |doc, state| {
			if state.value.is_empty() && !state.controlled && !member.disabled {
				state.value.clone_from(&member.value);
			}
			state.members.set(doc, tabs, member);
		});
	}
}

impl RetainedComponent for TabPanel {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-tab-panel", &crate::collapsible::HIDDEN));

	/// # Panics
	/// Outside [`Tabs`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "tabpanel");
		doc.set_attr(root, "tabindex", "0");
		doc.append(parent, root);
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
		let value = state.value.clone();
		doc.update_component::<Tabs, _>(owner(doc, root), |doc, state| {
			state
				.panels
				.retain(|(old, _)| *old != root && doc.is_attached(*old));
			state.panels.push((root, value));
		});
	}
}
