//! A button without a look.

use std::convert::Infallible;

use stencil_ui::{Document, NodeId, Props, RetainedComponent, Sheet, Tag, sheet};

/// Removes the browser's button look; every control that is a button shares it.
pub const RESET: Sheet = sheet!("../styles/button.css");

/// `<button>` holding the caller's children. Subscribe to its clicks with
/// `Document::on`; Enter and Space click it too.
#[derive(Clone, Debug, Props)]
pub struct Button {
	/// Ignores clicks and leaves the Tab order.
	disabled: bool,
	/// Accessible name, for a button whose content is not text.
	#[prop(into)]
	label:    Option<String>,
}

/// What a mounted [`Button`] shows.
#[derive(Debug)]
pub struct ButtonState(Button);

impl RetainedComponent for Button {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = ButtonState;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-button", &RESET));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ButtonState) {
		let root = doc.create(Tag::Button);
		doc.append(parent, root);
		crate::ignore_clicks_when_disabled(doc, root);
		(root, ButtonState(props))
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut ButtonState, props: Self) {
		state.0 = props;
	}

	fn render(doc: &mut Document, root: NodeId, ButtonState(props): &mut ButtonState) {
		doc.set_attr(root, "disabled", props.disabled);
		crate::set_label(doc, root, props.label.as_deref());
	}
}
