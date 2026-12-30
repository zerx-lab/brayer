//! Content over the page, which waits until it closes, without a look.

use stencil_ui::{
	Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag,
	placement::Side,
	sheet,
	top_layer::{InputTrap, LayerTier},
};

use crate::overlay;

/// What a [`Dialog`] is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogKind {
	/// Closed by Escape or a press on its backdrop.
	#[default]
	Dialog,
	/// Asks for an answer: a press on its backdrop does not close it.
	Alert,
	/// A dialog that stands on an edge of the window, its `data-side`.
	Sheet(Side),
}

/// ```html
/// <div data-state>
///   <div part="popup" role="dialog" aria-modal="true"></div>
/// </div>
/// ```
///
/// The outer element is the backdrop and fills the window; the popup holds the
/// caller's children, and the app's CSS places it. `data-state` is `open` or
/// `closed` on both, and on the trigger. It leaves with the transitions the
/// closed state starts on the backdrop.
///
/// While open the page behind takes no input and Tab stays inside. Opening
/// moves focus to the first Tab stop, or to the popup; closing returns it.
#[derive(Clone, Debug, Props)]
pub struct Dialog {
	/// A control that opens it when clicked. Fixed at mount.
	trigger: Option<NodeId>,
	/// Controls whether it is open.
	open:    Option<bool>,
	/// What it is for.
	kind:    DialogKind,
	/// Accessible name: its title.
	#[prop(into)]
	label:   Option<String>,
}

/// The user opened or closed a [`Dialog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogChange {
	/// The dialog.
	pub target: NodeId,
	/// The state asked for.
	pub open:   bool,
}

/// State of a mounted [`Dialog`].
#[derive(Debug)]
pub struct DialogState {
	popup: NodeId,
	open:  bool,
	props: Dialog,
}

impl Dialog {
	/// Whether the dialog mounted at `root` is open.
	pub fn is_open(doc: &Document, root: NodeId) -> bool {
		doc.component_state::<Self>(root)
			.is_some_and(|state| state.open)
	}

	/// Opens or closes the dialog mounted at `root` as the user would: a
	/// controlled one only reports the change.
	pub fn set_open(doc: &mut Document, root: NodeId, open: bool) {
		let changed = doc.update_component::<Self, _>(root, |doc, state| {
			if state.props.open.is_some() {
				state.open != open
			} else {
				state.show(doc, root, open)
			}
		});
		if changed == Some(true) {
			doc.emit(root, DialogChange { target: root, open });
		}
	}
}

impl DialogState {
	/// Opens or closes it; returns whether that changed anything.
	fn show(&mut self, doc: &mut Document, root: NodeId, open: bool) -> bool {
		if self.open == open || (open && !doc.is_attached(root)) {
			return false;
		}
		self.open = open;
		if open {
			doc.cancel_exit(root);
			doc.show_top_layer(root, LayerTier::Modal, InputTrap::Modal);
			if self.props.trigger.is_some() {
				doc.set_layer_return_focus(root, self.props.trigger);
			}
			// What Tab visits is known once the popup has a style.
			let popup = self.popup;
			doc.after_layout(root, move |doc| {
				if Dialog::is_open(doc, root) && doc.focused_within(popup).is_none() {
					let first = doc.tab_stops(popup).first().copied();
					doc.focus(first.unwrap_or(popup));
				}
			});
		} else {
			overlay::close(doc, root);
		}
		true
	}
}

impl RetainedComponent for Dialog {
	type Action = DialogChange;
	type Props<'a> = Self;
	type State = DialogState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-dialog", &sheet!("../styles/dialog.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, DialogState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "hidden", true);
		let popup = doc.create(Tag::Div);
		doc.set_attr(popup, "part", "popup");
		doc.set_attr(popup, "aria-modal", "true");
		doc.set_attr(popup, "tabindex", "-1");
		doc.append(root, popup);
		doc.append(parent, root);

		if let Some(trigger) = props.trigger {
			doc.set_attr(trigger, "aria-haspopup", "dialog");
			doc.on(trigger, EventKind::Click, move |doc, _| Dialog::set_open(doc, root, true));
		}
		doc.on(root, EventKind::Click, move |doc, ev| {
			let alert = doc
				.component_state::<Self>(root)
				.is_some_and(|state| state.props.kind == DialogKind::Alert);
			if ev.target == root && !alert {
				Dialog::set_open(doc, root, false);
			}
		});
		doc.on_layer_dismiss(root, move |doc| Dialog::set_open(doc, root, false));

		let open = props.open == Some(true);
		let mut state = DialogState { popup, open: false, props };
		if open {
			state.show(doc, root, true);
		}
		(root, state)
	}

	fn slot(_: &Document, _: NodeId, state: &DialogState) -> NodeId {
		state.popup
	}

	fn patch(doc: &mut Document, root: NodeId, state: &mut DialogState, props: Self) {
		let trigger = state.props.trigger;
		let open = props.open.unwrap_or(state.open);
		state.props = Self { trigger, ..props };
		state.show(doc, root, open);
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut DialogState) {
		let DialogState { popup, open, ref props } = *state;
		let data = if open { "open" } else { "closed" };
		doc.set_attr(root, "data-state", data);
		doc.set_attr(popup, "data-state", data);
		let role = if props.kind == DialogKind::Alert {
			"alertdialog"
		} else {
			"dialog"
		};
		doc.set_attr(popup, "role", role);
		if let DialogKind::Sheet(side) = props.kind {
			doc.set_attr(root, "data-side", overlay::side_name(side));
		} else {
			doc.remove_attr(root, "data-side");
		}
		crate::set_label(doc, popup, props.label.as_deref());
		if let Some(trigger) = props.trigger {
			doc.set_attr(trigger, "aria-expanded", crate::aria(open));
			doc.set_attr(trigger, "data-state", data);
		}
	}
}
