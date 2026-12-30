//! Steps through numbered pages, without a look.

use stencil_ui::{Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::Button;

/// ```html
/// <nav>
///   <button part="previous"></button>
///   <div part="pages">
///     <button part="page" aria-current="page">1</button>
///     <span part="gap">…</span>
///   </div>
///   <button part="next"></button>
/// </nav>
/// ```
///
/// The first and last page always show, with those around the current one.
/// `data-state` of a page is `active` or `inactive`.
#[derive(Clone, Debug, Props)]
pub struct Pagination {
	/// Controls the current page, from 1.
	page:         Option<usize>,
	/// The first page of an uncontrolled one.
	#[prop(default = 1)]
	default_page: usize,
	/// How many pages there are.
	#[prop(default = 1)]
	count:        usize,
	/// Pages shown on either side of the current one.
	#[prop(default = 1)]
	siblings:     usize,
	/// Text of the button to the previous page.
	#[prop(into, default = "Previous".to_owned())]
	previous:     String,
	/// Text of the button to the next page.
	#[prop(into, default = "Next".to_owned())]
	next:         String,
	/// Accessible name.
	#[prop(into, default = "Pages".to_owned())]
	label:        String,
}

/// The user went to another page of a [`Pagination`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaginationChange {
	/// The pagination.
	pub target: NodeId,
	/// The page asked for, from 1.
	pub page:   usize,
}

/// State of a mounted [`Pagination`].
#[derive(Debug)]
pub struct PaginationState {
	previous: NodeId,
	pages:    NodeId,
	next:     NodeId,
	page:     usize,
	/// What `pages` shows; `None` is a gap.
	shown:    Vec<Option<usize>>,
	props:    Pagination,
}

impl Pagination {
	/// The current page of the pagination mounted at `root`.
	pub fn page_of(doc: &Document, root: NodeId) -> usize {
		doc.component_state::<Self>(root)
			.map_or(1, |state| state.page)
	}
}

/// The pages to show around `page`; a gap stands for two or more.
fn shown(page: usize, count: usize, siblings: usize) -> Vec<Option<usize>> {
	let from = page.saturating_sub(siblings).max(1);
	let to = (page + siblings).min(count);
	let mut out = Vec::new();
	let mut last = 0;
	for n in (1..=count).filter(|&n| n == 1 || n == count || (from..=to).contains(&n)) {
		match n - last {
			1 => {},
			2 => out.push(Some(n - 1)),
			_ => out.push(None),
		}
		out.push(Some(n));
		last = n;
	}
	out
}

fn go(doc: &mut Document, root: NodeId, to: impl FnOnce(usize) -> usize) {
	let changed = doc.update_component::<Pagination, _>(root, |_, state| {
		let page = to(state.page).clamp(1, state.props.count.max(1));
		let changed = page != state.page;
		if state.props.page.is_none() {
			state.page = page;
		}
		changed.then_some(page)
	});
	if let Some(Some(page)) = changed {
		doc.emit(root, PaginationChange { target: root, page });
	}
}

impl RetainedComponent for Pagination {
	type Action = PaginationChange;
	type Props<'a> = Self;
	type State = PaginationState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, PaginationState) {
		let root = doc.create(Tag::Nav);
		doc.append(parent, root);
		let previous = doc.mount_component::<Button>(root, Button::default());
		let pages = doc.create(Tag::Div);
		doc.append(root, pages);
		let next = doc.mount_component::<Button>(root, Button::default());
		for (node, part) in [(previous, "previous"), (pages, "pages"), (next, "next")] {
			doc.set_attr(node, "part", part);
		}
		doc.on(previous, EventKind::Click, move |doc, _| go(doc, root, |page| page - 1));
		doc.on(next, EventKind::Click, move |doc, _| go(doc, root, |page| page + 1));
		let page = props.page.unwrap_or(props.default_page);
		(root, PaginationState { previous, pages, next, page, shown: Vec::new(), props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut PaginationState, props: Self) {
		state.page = props.page.unwrap_or(state.page);
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut PaginationState) {
		let PaginationState { previous, pages, next, page, ref props, .. } = *state;
		let count = props.count.max(1);
		let page = page.clamp(1, count);
		state.page = page;
		crate::set_label(doc, root, Some(&props.label));
		for (button, text, end) in
			[(previous, &props.previous, page == 1), (next, &props.next, page == count)]
		{
			doc.set_text(button, text);
			doc.patch_component::<Button>(button, Button::default().disabled(end));
		}

		let had_focus = doc.focused_within(pages).is_some();
		let show = shown(page, count, props.siblings);
		if show != state.shown {
			for old in doc.children(pages).to_vec() {
				doc.remove(old);
			}
			for &item in &show {
				let Some(n) = item else {
					let gap = doc.create(Tag::Span);
					doc.set_attr(gap, "part", "gap");
					doc.set_attr(gap, "aria-hidden", "true");
					doc.append_text(gap, "…");
					doc.append(pages, gap);
					continue;
				};
				let button = doc.mount_component::<Button>(pages, Button::default());
				doc.set_attr(button, "part", "page");
				doc.append_text(button, &n.to_string());
				doc.on(button, EventKind::Click, move |doc, _| go(doc, root, |_| n));
			}
			state.shown = show;
		}
		for (&node, &item) in doc.children(pages).to_vec().iter().zip(&state.shown) {
			let Some(n) = item else {
				continue;
			};
			let on = n == page;
			doc.set_attr(node, "data-state", if on { "active" } else { "inactive" });
			if on {
				doc.set_attr(node, "aria-current", "page");
				// The button that was clicked may be gone.
				if had_focus {
					doc.focus(node);
				}
			} else {
				doc.remove_attr(node, "aria-current");
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::shown;

	#[test]
	fn a_gap_never_stands_for_a_single_page() {
		let read = |page, count| {
			shown(page, count, 1)
				.into_iter()
				.map(|item| item.map_or("…".to_owned(), |n| n.to_string()))
				.collect::<Vec<_>>()
				.join(" ")
		};
		assert_eq!(read(1, 1), "1");
		assert_eq!(read(1, 9), "1 2 … 9");
		assert_eq!(read(4, 9), "1 2 3 4 5 … 9");
		assert_eq!(read(5, 9), "1 … 4 5 6 … 9");
		assert_eq!(read(9, 9), "1 … 8 9");
	}
}
