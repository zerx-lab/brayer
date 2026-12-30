//! Pages over pages, with a way back, without a look.

use stencil_ui::{Document, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::{collapsible::HIDDEN, overlay::LEAVING};

/// ```html
/// <div data-direction="forward">
///   <div part="page"></div>
/// </div>
/// ```
///
/// Shows the last of the pages pushed on it. Those below stay mounted,
/// `hidden`, with what they hold, and get focus back where it was. Pages popped
/// can be brought back until the next push.
///
/// `data-direction` is `forward` or `back`, the way of the last change. The
/// page that leaves has the class `closing` while its transitions run; place
/// the pages over each other for the two to overlap.
#[derive(Clone, Debug, Props)]
pub struct NavStack {
	/// Accessible name.
	#[prop(into)]
	label: Option<String>,
}

/// Another page of a [`NavStack`] shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavStackChange {
	/// The stack.
	pub target: NodeId,
	/// How many pages it holds, the one that shows included.
	pub depth:  usize,
	/// How many popped pages can be brought back.
	pub ahead:  usize,
}

#[derive(Clone, Copy, Debug)]
struct Page {
	node:  NodeId,
	/// What had focus when it was left.
	focus: Option<NodeId>,
}

/// State of a mounted [`NavStack`].
#[derive(Debug)]
pub struct NavStackState {
	pages: Vec<Page>,
	/// Popped pages, the last popped last.
	ahead: Vec<Page>,
	back:  bool,
	label: Option<String>,
}

impl NavStack {
	/// Pushes a page that `build` fills onto the stack mounted at `root`.
	pub fn push(
		doc: &mut Document,
		root: NodeId,
		build: impl FnOnce(&mut Document, NodeId),
	) -> Option<NodeId> {
		doc.component_state::<Self>(root)?;
		let node = page(doc, root);
		build(doc, node);
		change(doc, root, false, false, |doc, state| {
			for page in state.ahead.drain(..) {
				doc.remove(page.node);
			}
			state.pages.push(Page { node, focus: None });
			true
		});
		Some(node)
	}

	/// Puts a page that `build` fills in place of the one that shows, which is
	/// removed.
	pub fn replace(
		doc: &mut Document,
		root: NodeId,
		build: impl FnOnce(&mut Document, NodeId),
	) -> Option<NodeId> {
		doc.component_state::<Self>(root)?;
		let node = page(doc, root);
		build(doc, node);
		change(doc, root, false, true, |_, state| {
			state.pages.pop();
			state.pages.push(Page { node, focus: None });
			true
		});
		Some(node)
	}

	/// Goes back a page; the first one stays.
	pub fn pop(doc: &mut Document, root: NodeId) -> bool {
		change(doc, root, true, false, |_, state| {
			if state.pages.len() < 2 {
				return false;
			}
			state.ahead.extend(state.pages.pop());
			true
		})
	}

	/// Goes back to the first page.
	pub fn pop_to_root(doc: &mut Document, root: NodeId) -> bool {
		change(doc, root, true, false, |_, state| {
			if state.pages.len() < 2 {
				return false;
			}
			state.ahead.extend(state.pages.drain(1..).rev());
			true
		})
	}

	/// Brings back the page popped last.
	pub fn forward(doc: &mut Document, root: NodeId) -> bool {
		change(doc, root, false, false, |_, state| {
			let Some(page) = state.ahead.pop() else {
				return false;
			};
			state.pages.push(page);
			true
		})
	}

	/// How many pages the stack mounted at `root` holds.
	pub fn depth(doc: &Document, root: NodeId) -> usize {
		doc.component_state::<Self>(root)
			.map_or(0, |state| state.pages.len())
	}
}

fn page(doc: &mut Document, root: NodeId) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_attr(node, "part", "page");
	doc.set_attr(node, "tabindex", "-1");
	doc.set_attr(node, "hidden", true);
	doc.append(root, node);
	node
}

/// Shows the last page after `f` changed them, if it did. The one that showed
/// is hidden once it has left, or removed with `remove`.
fn change(
	doc: &mut Document,
	root: NodeId,
	back: bool,
	remove: bool,
	f: impl FnOnce(&mut Document, &mut NavStackState) -> bool,
) -> bool {
	let changed = doc.update_component::<NavStack, _>(root, |doc, state| {
		let had_focus = doc.focused_within(root).is_some();
		let old = state.pages.last().map(|page| page.node);
		if let Some(page) = state.pages.last_mut() {
			page.focus = doc.focused_within(page.node);
		}
		if !f(doc, state) {
			return None;
		}
		state.back = back;
		let new = *state.pages.last()?;
		if let Some(old) = old {
			doc.set_attr(old, "inert", true);
			doc.exit_then(old, LEAVING, move |doc| {
				if remove {
					doc.remove(old);
				} else {
					doc.set_attr(old, "hidden", true);
				}
			});
		}
		doc.cancel_exit(new.node);
		doc.remove_attr(new.node, "inert");
		doc.remove_attr(new.node, "hidden");
		if had_focus {
			let focus = new.focus.filter(|&node| doc.is_attached(node));
			doc.focus(focus.unwrap_or(new.node));
		}
		Some(NavStackChange { target: root, depth: state.pages.len(), ahead: state.ahead.len() })
	});
	let Some(Some(change)) = changed else {
		return false;
	};
	doc.emit(root, change);
	true
}

impl RetainedComponent for NavStack {
	type Action = NavStackChange;
	type Props<'a> = Self;
	type State = NavStackState;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-nav-stack", &HIDDEN));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, NavStackState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let state =
			NavStackState { pages: Vec::new(), ahead: Vec::new(), back: false, label: props.label };
		(root, state)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut NavStackState, props: Self) {
		state.label = props.label;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut NavStackState) {
		doc.set_attr(root, "data-direction", if state.back { "back" } else { "forward" });
		crate::set_label(doc, root, state.label.as_deref());
	}
}
