//! A check that is on, off or mixed, without a look.

use stencil_ui::{Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag};

/// What a [`Checkbox`] shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Checked {
	/// Not checked.
	#[default]
	Off,
	/// Checked.
	On,
	/// Some of what it stands for is checked. A click checks it.
	Mixed,
}

impl From<bool> for Checked {
	fn from(on: bool) -> Self {
		if on { Self::On } else { Self::Off }
	}
}

/// `<button role="checkbox"><span part="indicator"></span></button>`; children,
/// such as its text, follow the indicator. `data-state` is `checked`,
/// `unchecked` or `indeterminate` on both.
#[derive(Clone, Debug, Props)]
pub struct Checkbox {
	/// Controls the state.
	#[prop(into)]
	checked:         Option<Checked>,
	/// The first state of an uncontrolled checkbox.
	#[prop(into)]
	default_checked: Checked,
	/// Ignores clicks and leaves the Tab order.
	disabled:        bool,
	/// Accessible name, for a checkbox without text.
	#[prop(into)]
	label:           Option<String>,
}

/// The user checked or cleared a [`Checkbox`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckboxChange {
	/// The checkbox.
	pub target:  NodeId,
	/// The state asked for.
	pub checked: bool,
}

/// State of a mounted [`Checkbox`].
#[derive(Debug)]
pub struct CheckboxState {
	indicator:  NodeId,
	checked:    Checked,
	controlled: bool,
	disabled:   bool,
	label:      Option<String>,
}

impl Checkbox {
	/// What the checkbox mounted at `root` shows.
	pub fn checked_of(doc: &Document, root: NodeId) -> Checked {
		doc.component_state::<Self>(root)
			.map_or(Checked::Off, |state| state.checked)
	}
}

fn flip(doc: &mut Document, root: NodeId) {
	let checked = Checkbox::checked_of(doc, root) != Checked::On;
	doc.update_component::<Checkbox, _>(root, |_, state| {
		if !state.controlled {
			state.checked = checked.into();
		}
	});
	doc.emit(root, CheckboxChange { target: root, checked });
}

impl RetainedComponent for Checkbox {
	type Action = CheckboxChange;
	type Props<'a> = Self;
	type State = CheckboxState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-checkbox", &crate::button::RESET));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, CheckboxState) {
		let root = doc.create(Tag::Button);
		doc.set_attr(root, "role", "checkbox");
		let indicator = doc.create(Tag::Span);
		doc.set_attr(indicator, "part", "indicator");
		doc.set_attr(indicator, "aria-hidden", "true");
		doc.append(root, indicator);
		doc.append(parent, root);
		crate::ignore_clicks_when_disabled(doc, root);
		doc.on(root, EventKind::Click, move |doc, _| flip(doc, root));
		(root, CheckboxState {
			indicator,
			checked: props.checked.unwrap_or(props.default_checked),
			controlled: props.checked.is_some(),
			disabled: props.disabled,
			label: props.label,
		})
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut CheckboxState, props: Self) {
		state.controlled = props.checked.is_some();
		state.checked = props.checked.unwrap_or(state.checked);
		state.disabled = props.disabled;
		state.label = props.label;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut CheckboxState) {
		let (aria, data) = match state.checked {
			Checked::Off => ("false", "unchecked"),
			Checked::On => ("true", "checked"),
			Checked::Mixed => ("mixed", "indeterminate"),
		};
		doc.set_attr(root, "aria-checked", aria);
		doc.set_attr(root, "data-state", data);
		doc.set_attr(state.indicator, "data-state", data);
		doc.set_attr(root, "disabled", state.disabled);
		crate::set_label(doc, root, state.label.as_deref());
	}
}
