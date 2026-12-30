//! How far along something is, without a look.

use std::convert::Infallible;

use stencil_ui::{Document, NodeId, Props, RetainedComponent, Sheet, Tag};

/// `<div role="progressbar"><div part="indicator"></div></div>`.
///
/// `--value` on it is the part done, from 0 to 1, for the app's CSS to draw:
/// `width: calc(var(--value) * 100%)`. `data-state` is `loading`, `complete`,
/// or `indeterminate` without a value.
#[derive(Clone, Debug, Props)]
pub struct Progress {
	/// How much is done; unset while that is not known.
	value: Option<f64>,
	/// How much there is.
	#[prop(default = 100.0)]
	max:   f64,
	/// Accessible name.
	#[prop(into)]
	label: Option<String>,
}

impl RetainedComponent for Progress {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "progressbar");
		doc.set_attr(root, "aria-valuemin", "0");
		let indicator = doc.create(Tag::Div);
		doc.set_attr(indicator, "part", "indicator");
		doc.append(root, indicator);
		doc.append(parent, root);
		(root, props)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut Self, props: Self) {
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		crate::set_label(doc, root, state.label.as_deref());
		doc.set_attr(root, "aria-valuemax", state.max.to_string());
		let Some(value) = state.value else {
			doc.remove_attr(root, "aria-valuenow");
			doc.set_attr(root, "data-state", "indeterminate");
			doc.set_style(root, "");
			return;
		};
		let value = value.clamp(0.0, state.max);
		let part = if state.max > 0.0 {
			value / state.max
		} else {
			0.0
		};
		doc.set_attr(root, "aria-valuenow", value.to_string());
		doc.set_attr(root, "data-state", if part >= 1.0 { "complete" } else { "loading" });
		doc.set_style(root, format!("--value: {part}"));
	}
}
