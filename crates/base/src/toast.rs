//! Messages that come and go by themselves, without a look.

use stencil_ui::{
	Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag, sheet,
	top_layer::{InputTrap, LayerTier},
};

use crate::{Button, overlay::LEAVING};

/// A message for [`Toasts::push`].
#[derive(Clone, Debug, Props)]
pub struct Toast {
	/// What happened.
	#[prop(into)]
	title:   String,
	/// More about it.
	#[prop(into)]
	text:    String,
	/// The text of a button that reports [`ToastAction`] and closes it. What
	/// it does must also be possible elsewhere: the toast leaves.
	#[prop(into)]
	action:  Option<String>,
	/// Interrupts a screen reader: for failures only.
	urgent:  bool,
	/// How long it stays, in ms; 0 leaves it until it is closed.
	#[prop(default = 5000.0)]
	timeout: f64,
}

/// ```html
/// <div role="region">
///   <div part="toast" role="status">
///     <div part="title"></div>
///     <div part="text"></div>
///     <button part="action"></button>
///     <button part="close"></button>
///   </div>
/// </div>
/// ```
///
/// The window's stack of toasts, the newest last: mount one under the body and
/// place it with CSS. A toast has `role="alert"` when urgent and the class
/// `closing` while it leaves; the app draws the close button, `×` unless its
/// CSS says otherwise. None leaves while the pointer or focus is on the stack.
#[derive(Clone, Debug, Props)]
pub struct Toasts {
	/// The most to show; the oldest leave first.
	#[prop(default = 3)]
	limit:       usize,
	/// Accessible name of the stack.
	#[prop(into, default = "Notifications".to_owned())]
	label:       String,
	/// Accessible name of the close buttons.
	#[prop(into, default = "Close".to_owned())]
	close_label: String,
}

/// The user pressed the action of a [`Toast`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastAction {
	/// The toast, as [`Toasts::push`] returned it.
	pub toast: NodeId,
}

/// State of a mounted [`Toasts`].
#[derive(Debug)]
pub struct ToastsState {
	/// Each toast on show and how long it stays, the oldest first.
	items: Vec<(NodeId, f64)>,
	/// The pointer or focus is on the stack.
	held:  bool,
	props: Toasts,
}

impl Toasts {
	/// Shows `toast` in the stack mounted at `root`.
	pub fn push(doc: &mut Document, root: NodeId, toast: Toast) -> Option<NodeId> {
		let state = doc.component_state::<Self>(root)?;
		let (limit, close) = (state.props.limit.max(1), state.props.close_label.clone());
		let over = (state.items.len() + 1).saturating_sub(limit);
		let old: Vec<_> = state.items[..over].iter().map(|&(node, _)| node).collect();
		for node in old {
			Self::close(doc, root, node);
		}

		let item = doc.create(Tag::Div);
		doc.set_attr(item, "part", "toast");
		doc.set_attr(item, "role", if toast.urgent { "alert" } else { "status" });
		for (part, text) in [("title", &toast.title), ("text", &toast.text)] {
			if !text.is_empty() {
				let node = doc.create(Tag::Div);
				doc.set_attr(node, "part", part);
				doc.append_text(node, text);
				doc.append(item, node);
			}
		}
		doc.append(root, item);
		if let Some(text) = &toast.action {
			let action = button(doc, root, item, "action", Button::default(), text);
			doc.on(action, EventKind::Click, move |doc, _| {
				doc.emit(root, ToastAction { toast: item });
				Self::close(doc, root, item);
			});
		}
		let dismiss = button(doc, root, item, "close", Button::default().label(close), "×");
		doc.on(dismiss, EventKind::Click, move |doc, _| Self::close(doc, root, item));

		doc.update_component::<Self, _>(root, |doc, state| {
			if state.items.is_empty() {
				doc.show_top_layer(root, LayerTier::Tooltip, InputTrap::None);
			}
			state.items.push((item, toast.timeout));
			if !state.held {
				arm(doc, root, item, toast.timeout);
			}
		});
		Some(item)
	}

	/// Closes `toast` in the stack mounted at `root`.
	pub fn close(doc: &mut Document, root: NodeId, toast: NodeId) {
		doc.update_component::<Self, _>(root, |doc, state| {
			let before = state.items.len();
			state.items.retain(|&(node, _)| node != toast);
			if state.items.len() == before {
				return;
			}
			if state.items.is_empty() {
				state.held = false;
			}
			doc.exit_then(toast, LEAVING, move |doc| {
				doc.remove(toast);
				let empty = doc
					.component_state::<Self>(root)
					.is_some_and(|state| state.items.is_empty());
				if empty {
					doc.hide_top_layer(root);
				}
			});
		});
	}
}

/// Mounts a button of a toast; focus on it holds the stack.
fn button(
	doc: &mut Document,
	root: NodeId,
	item: NodeId,
	part: &'static str,
	props: Button,
	text: &str,
) -> NodeId {
	let node = doc.mount_component::<Button>(item, props);
	doc.set_attr(node, "part", part);
	doc.append_text(node, text);
	doc.on(node, EventKind::Focus, move |doc, _| hold(doc, root, true));
	doc.on(node, EventKind::Blur, move |doc, _| hold(doc, root, false));
	node
}

/// Closes `toast` after `ms`, in place of what was scheduled, unless the stack
/// is held by then.
fn arm(doc: &mut Document, root: NodeId, toast: NodeId, ms: f64) {
	if ms > 0.0 {
		doc.debounce(toast, ms, move |doc| {
			let held = doc
				.component_state::<Toasts>(root)
				.is_some_and(|state| state.held);
			if !held {
				Toasts::close(doc, root, toast);
			}
		});
	}
}

/// Keeps the toasts, or lets them go and starts their clocks over.
fn hold(doc: &mut Document, root: NodeId, held: bool) {
	doc.update_component::<Toasts, _>(root, |doc, state| {
		if state.held == held {
			return;
		}
		state.held = held;
		if !held {
			for &(toast, ms) in &state.items {
				arm(doc, root, toast, ms);
			}
		}
	});
}

impl RetainedComponent for Toasts {
	type Action = ToastAction;
	type Props<'a> = Self;
	type State = ToastsState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-toasts", &sheet!("../styles/toast.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ToastsState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "region");
		doc.append(parent, root);
		doc.on(root, EventKind::PointerEnter, move |doc, _| hold(doc, root, true));
		doc.on(root, EventKind::PointerLeave, move |doc, _| hold(doc, root, false));
		(root, ToastsState { items: Vec::new(), held: false, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut ToastsState, props: Self) {
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut ToastsState) {
		crate::set_label(doc, root, Some(&state.props.label));
	}
}
