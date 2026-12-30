//! Content anchored to the control that opens it, without a look.

use stencil_ui::{
	Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag,
	placement::{Overflow, Side},
	sheet,
	top_layer::{Anchor, AnchorPlacement, AnchorSizing},
};

use crate::overlay;

/// How a [`Popover`] or a [`Popup`](crate::Popup) lines up along the side of
/// what it is anchored to, its trigger here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
	/// Its start edge on the trigger's; a tall one shrinks to the room.
	#[default]
	Start,
	/// Centered on the trigger.
	Center,
}

impl Align {
	pub(crate) const fn sizing(self) -> AnchorSizing {
		match self {
			Self::Start => AnchorSizing::Fit,
			Self::Center => AnchorSizing::Centered(Overflow::Prefer),
		}
	}
}

/// `<div role="dialog">` holding the caller's children, opened and closed by
/// clicks on its trigger, and closed by Escape or a press outside.
///
/// The surface stays mounted while closed, `hidden`, and keeps what its
/// children hold. `data-state` is `open` or `closed` on it and on the trigger.
/// It leaves with the transitions its closed state starts. Opening moves focus
/// to its first Tab stop, or to itself.
///
/// It bubbles events to the parent it is mounted under, wherever it is drawn.
#[derive(Clone, Debug, Props)]
pub struct Popover {
	/// The control that opens it, required. Fixed at mount.
	trigger: Option<NodeId>,
	/// Controls whether it is open. One outside the document stays closed.
	open:    Option<bool>,
	/// The side of the trigger to try first.
	#[prop(default = Side::Below)]
	side:    Side,
	/// How it lines up with the trigger.
	align:   Align,
	/// Space between the trigger and the surface, in px.
	#[prop(default = 4.0)]
	gap:     f32,
	/// Space kept from the window's edges, in px.
	#[prop(default = 8.0)]
	margin:  f32,
	/// Accessible name.
	#[prop(into)]
	label:   Option<String>,
}

/// The user opened or closed a [`Popover`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopoverChange {
	/// The popover.
	pub target: NodeId,
	/// The state asked for.
	pub open:   bool,
}

/// State of a mounted [`Popover`].
#[derive(Debug)]
pub struct PopoverState {
	trigger:    NodeId,
	open:       bool,
	controlled: bool,
	placement:  AnchorPlacement,
	sizing:     AnchorSizing,
	label:      Option<String>,
}

impl Popover {
	/// Whether the popover mounted at `root` is open.
	pub fn is_open(doc: &Document, root: NodeId) -> bool {
		doc.component_state::<Self>(root)
			.is_some_and(|state| state.open)
	}

	/// Opens or closes the popover mounted at `root` as the user would: a
	/// controlled one only reports the change.
	pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
		let changed = doc.update_component::<Self, _>(root, |doc, state| {
			if state.controlled {
				state.open != open
			} else {
				state.show(doc, root, open)
			}
		});
		if changed == Some(true) {
			doc.emit(root, PopoverChange { target: root, open });
		}
	}

	fn placement(&self, trigger: NodeId) -> (AnchorPlacement, AnchorSizing) {
		let placement = AnchorPlacement {
			anchor: Anchor::Node(trigger),
			prefer: self.side,
			gap:    self.gap,
			margin: self.margin,
		};
		(placement, self.align.sizing())
	}
}

impl PopoverState {
	/// Opens or closes the surface; returns whether that changed anything.
	fn show(&mut self, doc: &mut Document, root: NodeId, open: bool) -> bool {
		if self.open == open {
			return false;
		}
		if open {
			if !overlay::open(doc, root, self.trigger, self.placement, self.sizing) {
				return false;
			}
			// What Tab visits is known once the surface has a style.
			doc.after_layout(root, move |doc| {
				if Popover::is_open(doc, root) && doc.focused_within(root).is_none() {
					let first = doc.tab_stops(root).first().copied();
					doc.focus(first.unwrap_or(root));
				}
			});
		} else {
			overlay::close(doc, root);
		}
		self.open = open;
		true
	}
}

impl RetainedComponent for Popover {
	type Action = PopoverChange;
	type Props<'a> = Self;
	type State = PopoverState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-popover", &sheet!("../styles/popover.css")));

	/// # Panics
	/// Without a [`Popover::trigger`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, PopoverState) {
		let trigger = props.trigger.expect("a popover needs a trigger");
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "dialog");
		doc.set_attr(root, "tabindex", "-1");
		doc.set_attr(root, "data-state", "closed");
		doc.set_attr(root, "hidden", true);
		doc.append(parent, root);

		doc.set_attr(trigger, "aria-haspopup", "dialog");
		doc.on(trigger, EventKind::Click, move |doc, _| {
			let open = Popover::is_open(doc, root);
			Popover::set_open(doc, root, !open);
		});
		doc.on_layer_dismiss(root, move |doc| Popover::set_open(doc, root, false));

		let (placement, sizing) = props.placement(trigger);
		let mut state = PopoverState {
			trigger,
			open: false,
			controlled: props.open.is_some(),
			placement,
			sizing,
			label: props.label,
		};
		if props.open == Some(true) {
			state.show(doc, root, true);
		}
		(root, state)
	}

	fn patch(doc: &mut Document, root: NodeId, state: &mut PopoverState, props: Self) {
		(state.placement, state.sizing) = props.placement(state.trigger);
		state.controlled = props.open.is_some();
		state.label = props.label;
		if !state.show(doc, root, props.open.unwrap_or(state.open)) && state.open {
			doc.set_layer_anchor_sizing(root, Some(state.placement), state.sizing);
		}
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut PopoverState) {
		crate::set_label(doc, root, state.label.as_deref());
		doc.set_attr(state.trigger, "aria-expanded", crate::aria(state.open));
		doc.set_attr(state.trigger, "data-state", if state.open { "open" } else { "closed" });
	}
}
