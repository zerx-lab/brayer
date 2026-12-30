//! An on/off switch without a look.

use stencil_ui::{Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag};

/// `<button role="switch"><span part="thumb"></span></button>`, the button
/// being the track; `data-state` is `checked` or `unchecked`. Children follow
/// the thumb.
#[derive(Clone, Debug, Props)]
pub struct Switch {
	/// Controls the state.
	checked:         Option<bool>,
	/// The first state of an uncontrolled switch.
	default_checked: bool,
	/// Ignores clicks and leaves the Tab order.
	disabled:        bool,
	/// Accessible name.
	#[prop(into)]
	label:           Option<String>,
}

/// The user flipped a [`Switch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwitchChange {
	/// The switch.
	pub target:  NodeId,
	/// The state asked for.
	pub checked: bool,
}

/// State of a mounted [`Switch`].
#[derive(Debug)]
pub struct SwitchState {
	checked:    bool,
	controlled: bool,
	disabled:   bool,
	label:      Option<String>,
}

impl Switch {
	/// Whether the switch mounted at `root` is on.
	pub fn is_checked(doc: &Document, root: NodeId) -> bool {
		doc.component_state::<Self>(root)
			.is_some_and(|state| state.checked)
	}
}

fn flip(doc: &mut Document, root: NodeId) {
	let checked = !Switch::is_checked(doc, root);
	doc.update_component::<Switch, _>(root, |_, state| {
		if !state.controlled {
			state.checked = checked;
		}
	});
	doc.emit(root, SwitchChange { target: root, checked });
}

impl RetainedComponent for Switch {
	type Action = SwitchChange;
	type Props<'a> = Self;
	type State = SwitchState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-switch", &crate::button::RESET));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, SwitchState) {
		let root = doc.create(Tag::Button);
		doc.set_attr(root, "role", "switch");
		let thumb = doc.create(Tag::Span);
		doc.set_attr(thumb, "part", "thumb");
		doc.set_attr(thumb, "aria-hidden", "true");
		doc.append(root, thumb);
		doc.append(parent, root);
		crate::ignore_clicks_when_disabled(doc, root);
		doc.on(root, EventKind::Click, move |doc, _| flip(doc, root));
		(root, SwitchState {
			checked:    props.checked.unwrap_or(props.default_checked),
			controlled: props.checked.is_some(),
			disabled:   props.disabled,
			label:      props.label,
		})
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut SwitchState, props: Self) {
		state.controlled = props.checked.is_some();
		state.checked = props.checked.unwrap_or(state.checked);
		state.disabled = props.disabled;
		state.label = props.label;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut SwitchState) {
		doc.set_attr(root, "disabled", state.disabled);
		doc.set_attr(root, "aria-checked", crate::aria(state.checked));
		doc.set_attr(
			root,
			"data-state",
			if state.checked {
				"checked"
			} else {
				"unchecked"
			},
		);
		crate::set_label(doc, root, state.label.as_deref());
	}
}
