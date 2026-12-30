//! A link the app opens, without a look.

use stencil_ui::{Document, EventKind, Key, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::group::plain_key;

/// `<a>` holding the caller's children. It opens nothing itself: the app gets
/// [`LinkOpen`] and goes to a page of its own or asks the system.
#[derive(Clone, Debug, Props)]
pub struct Link {
	/// Where it leads, in whatever form the app reads.
	#[prop(into)]
	href:     String,
	/// Ignores clicks and leaves the Tab order.
	disabled: bool,
	/// Accessible name, for a link whose content is not text.
	#[prop(into)]
	label:    Option<String>,
}

/// The user followed a [`Link`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkOpen {
	/// The link.
	pub target: NodeId,
	/// Its [`Link::href`].
	pub href:   String,
}

fn follow(doc: &mut Document, link: NodeId) {
	let href = doc
		.component_state::<Link>(link)
		.filter(|state| !state.disabled)
		.map(|state| state.href.clone());
	if let Some(href) = href {
		doc.emit(link, LinkOpen { target: link, href });
	}
}

impl RetainedComponent for Link {
	type Action = LinkOpen;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-link", &crate::button::RESET));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::A);
		doc.append(parent, root);
		doc.on(root, EventKind::Click, move |doc, ev| {
			ev.prevent();
			follow(doc, root);
		});
		// The engine clicks buttons on Enter, not links.
		doc.on(root, EventKind::KeyDown, move |doc, ev| {
			if plain_key(ev) == Some(Key::Enter) && !ev.repeat {
				ev.prevent();
				ev.stop();
				follow(doc, root);
			}
		});
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
		doc.set_attr(root, "role", "link");
		if state.disabled {
			doc.remove_attr(root, "href");
			doc.remove_attr(root, "tabindex");
			doc.set_attr(root, "aria-disabled", "true");
		} else {
			doc.set_attr(root, "href", state.href.clone());
			doc.set_attr(root, "tabindex", "0");
			doc.remove_attr(root, "aria-disabled");
		}
	}
}
