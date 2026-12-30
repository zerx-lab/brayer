//! A surface placed beside an element, which the app opens and closes.

use stencil_ui::{
	Document, NodeId, Props, RetainedComponent, Sheet, Tag,
	placement::Side,
	sheet,
	top_layer::{Anchor, AnchorPlacement, DismissReason},
};

use crate::{Align, overlay};

/// `<div>` holding the caller's children beside an element and above the page,
/// for surfaces [`Popover`](crate::Popover) does not fit: it has no role, moves
/// no focus into itself and listens to no trigger.
///
/// It shows what [`Popup::open`] says. Escape and a press outside it and its
/// anchor only report a [`PopupDismiss`], which the app may answer by closing
/// it. Focus left in it when it closes returns to the anchor.
///
/// The surface stays mounted while closed, `hidden`. `data-state` is `open` or
/// `closed`; it leaves with the transitions its closed state starts.
#[derive(Clone, Debug, Props)]
pub struct Popup {
	/// The element it stands beside, required.
	anchor: Option<NodeId>,
	/// Whether it shows. One outside the document stays closed.
	open:   bool,
	/// The side of the anchor to try first.
	#[prop(default = Side::Below)]
	side:   Side,
	/// How it lines up with the anchor.
	align:  Align,
	/// Space between the anchor and the surface, in px.
	#[prop(default = 4.0)]
	gap:    f32,
	/// Space kept from the window's edges, in px.
	#[prop(default = 8.0)]
	margin: f32,
}

/// The user asked an open [`Popup`] to go. It stays until the app closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PopupDismiss {
	/// The popup.
	pub target:  NodeId,
	/// Whether by a press outside, rather than by Escape.
	pub outside: bool,
}

/// State of a mounted [`Popup`].
#[derive(Debug)]
pub struct PopupState {
	open: bool,
}

impl Popup {
	/// Whether the popup mounted at `root` is open.
	pub fn is_open(doc: &Document, root: NodeId) -> bool {
		doc.component_state::<Self>(root)
			.is_some_and(|state| state.open)
	}

	/// Shows the surface at `root` where the props say, or hides it.
	fn apply(self, doc: &mut Document, root: NodeId, state: &mut PopupState) {
		let anchor = self.anchor.expect("a popup needs an anchor");
		if self.open {
			let placement = AnchorPlacement {
				anchor: Anchor::Node(anchor),
				prefer: self.side,
				gap:    self.gap,
				margin: self.margin,
			};
			state.open = overlay::open(doc, root, anchor, placement, self.align.sizing());
		} else if state.open {
			overlay::close(doc, root);
			state.open = false;
		}
	}
}

impl RetainedComponent for Popup {
	type Action = PopupDismiss;
	type Props<'a> = Self;
	type State = PopupState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-popup", &sheet!("../styles/popover.css")));

	/// # Panics
	/// Without a [`Popup::anchor`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, PopupState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "data-state", "closed");
		doc.set_attr(root, "hidden", true);
		doc.append(parent, root);
		doc.on_layer_dismiss_with_reason(root, move |doc, reason| {
			doc.emit(root, PopupDismiss { target: root, outside: reason == DismissReason::Light });
		});
		let mut state = PopupState { open: false };
		props.apply(doc, root, &mut state);
		(root, state)
	}

	fn patch(doc: &mut Document, root: NodeId, state: &mut PopupState, props: Self) {
		props.apply(doc, root, state);
	}

	fn render(_: &mut Document, _: NodeId, _: &mut PopupState) {}
}
