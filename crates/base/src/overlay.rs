//! Surfaces anchored to the control that opens them.

use stencil_ui::{
	Document, ExitTransition, NodeId,
	placement::Side,
	top_layer::{AnchorGeometry, AnchorPlacement, AnchorSizing, InputTrap, LayerTier},
};

/// The class a surface wears while it leaves; the exit lasts as long as the
/// transitions and animations the stylesheet runs meanwhile.
pub const LEAVING: ExitTransition = ExitTransition::class("closing");

/// Shows `surface` above the page. Escape and a press outside it and `invoker`
/// dismiss it, and focus left in it returns to `invoker`. Returns whether it
/// opened: a surface outside the document cannot.
pub fn open(
	doc: &mut Document,
	surface: NodeId,
	invoker: NodeId,
	placement: AnchorPlacement,
	sizing: AnchorSizing,
) -> bool {
	if !doc.is_attached(surface) || !doc.is_attached(invoker) {
		return false;
	}
	doc.cancel_exit(surface);
	doc.show_top_layer(surface, LayerTier::Popover, InputTrap::None);
	doc.set_layer_return_focus(surface, Some(invoker));
	doc.set_layer_light_dismiss(surface, Some(invoker));
	follow(doc, surface, placement, sizing);
	doc.set_attr(surface, "data-state", "open");
	true
}

/// Keeps `surface` beside its anchor and its `data-side` true.
pub fn follow(
	doc: &mut Document,
	surface: NodeId,
	placement: AnchorPlacement,
	sizing: AnchorSizing,
) {
	doc.observe_layer_anchor(surface, mark_side);
	doc.set_layer_anchor_sizing(surface, Some(placement), sizing);
}

/// Takes `surface` off the input stack at once and hides it after its exit.
pub fn close(doc: &mut Document, surface: NodeId) {
	doc.retire_top_layer(surface);
	doc.set_attr(surface, "data-state", "closed");
	doc.exit_then(surface, LEAVING, move |doc| {
		doc.hide_top_layer(surface);
		doc.set_layer_anchor(surface, None);
		doc.set_attr(surface, "hidden", true);
	});
}

/// A side as `data-side` spells it.
pub const fn side_name(side: Side) -> &'static str {
	match side {
		Side::Below => "below",
		Side::Above => "above",
		Side::Left => "left",
		Side::Right => "right",
	}
}

fn mark_side(doc: &mut Document, surface: NodeId, geometry: AnchorGeometry) {
	doc.set_attr(surface, "data-side", side_name(geometry.side));
}
