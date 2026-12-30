//! A person or a thing as a small picture, without a look.

use std::convert::Infallible;

use stencil_ui::{Document, NodeId, Props, RetainedComponent, Sheet, Tag, sheet};

/// ```html
/// <span role="img">
///   <span part="fallback">GH</span>
///   <img part="image">
/// </span>
/// ```
///
/// The picture lies over the initials, which show until it loads and when it
/// cannot. One that is transparent in places shows them through.
#[derive(Clone, Debug, Props)]
pub struct Avatar {
	/// Who or what it is: its accessible name, and where the initials are from.
	#[prop(into)]
	name:     String,
	/// Shown in place of the initials.
	#[prop(into)]
	fallback: Option<String>,
	/// The picture's URL.
	#[prop(into)]
	src:      Option<String>,
	/// Hides it from assistive technology, for one beside the name itself.
	hidden:   bool,
}

/// State of a mounted [`Avatar`].
#[derive(Debug)]
pub struct AvatarState {
	fallback: NodeId,
	image:    Option<NodeId>,
	props:    Avatar,
}

/// The first letters of the first and the last word of `name`, upper case.
fn initials(name: &str) -> String {
	let mut words = name
		.split_whitespace()
		.filter_map(|word| word.chars().next());
	let first = words.next();
	let last = words.next_back();
	first
		.into_iter()
		.chain(last)
		.flat_map(char::to_uppercase)
		.collect()
}

impl RetainedComponent for Avatar {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = AvatarState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-avatar", &sheet!("../styles/avatar.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, AvatarState) {
		let root = doc.create(Tag::Span);
		doc.set_attr(root, "role", "img");
		let fallback = doc.create(Tag::Span);
		doc.set_attr(fallback, "part", "fallback");
		doc.append(root, fallback);
		doc.append(parent, root);
		(root, AvatarState { fallback, image: None, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut AvatarState, props: Self) {
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut AvatarState) {
		let AvatarState { fallback, image, props } = state;
		match &props.fallback {
			Some(text) => doc.set_text(*fallback, text),
			None => doc.set_text(*fallback, &initials(&props.name)),
		}
		if let Some(src) = &props.src {
			let node = *image.get_or_insert_with(|| {
				let node = doc.create(Tag::Img);
				doc.set_attr(node, "part", "image");
				doc.append(root, node);
				node
			});
			doc.set_attr(node, "src", src.clone());
		} else if let Some(node) = image.take() {
			doc.remove(node);
		}
		crate::set_label(doc, root, Some(&props.name));
		doc.set_attr(root, "aria-hidden", crate::aria(props.hidden));
	}
}

#[cfg(test)]
mod tests {
	use super::initials;

	#[test]
	fn initials_are_of_the_first_and_last_word() {
		assert_eq!(initials("Grace Brewster Hopper"), "GH");
		assert_eq!(initials("  ada "), "A");
		assert_eq!(initials("王 小明"), "王小");
		assert_eq!(initials(""), "");
	}
}
