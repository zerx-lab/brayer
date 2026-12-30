//! Surfaces that show while a control is hovered or focused, without a look.

use std::convert::Infallible;

use stencil_ui::{
	Document, EventKind, Key, NodeId, Props, RetainedComponent, Sheet, Tag,
	placement::{Overflow, Side},
	sheet,
	top_layer::{Anchor, AnchorPlacement, AnchorSizing, InputTrap, LayerTier},
};

use crate::overlay;

/// How long after a tooltip closes the next one opens at once, in ms.
const WARM: f64 = 300.0;

const SHEET: Sheet = sheet!("../styles/popover.css");

/// `<div role="tooltip">` holding the caller's children: a few words about its
/// trigger, shown after a moment under the pointer or at once on keyboard
/// focus. A press or Escape hides it. `data-state` is `open` or `closed`.
///
/// It takes no input: put nothing in it that must be reached. It does not name
/// the trigger; give that a `label` of its own.
#[derive(Clone, Debug, Props)]
pub struct Tooltip {
	/// The control it is about, required. Fixed at mount.
	trigger: Option<NodeId>,
	/// The side of the trigger to try first.
	#[prop(default = Side::Above)]
	side:    Side,
	/// Space between the trigger and the surface, in px.
	#[prop(default = 6.0)]
	gap:     f32,
	/// Space kept from the window's edges, in px.
	#[prop(default = 8.0)]
	margin:  f32,
	/// How long the pointer rests before it shows, in ms.
	#[prop(default = 500.0)]
	delay:   f64,
}

/// `<div>` holding the caller's children: a preview of what its trigger leads
/// to. It stays while the pointer is on either. `data-state` is `open` or
/// `closed`.
///
/// Touch and keyboard may never open it: what it holds must also be where the
/// trigger leads.
#[derive(Clone, Debug, Props)]
pub struct HoverCard {
	/// The control it previews, required. Fixed at mount.
	trigger:     Option<NodeId>,
	/// The side of the trigger to try first.
	#[prop(default = Side::Below)]
	side:        Side,
	/// Space between the trigger and the surface, in px.
	#[prop(default = 6.0)]
	gap:         f32,
	/// Space kept from the window's edges, in px.
	#[prop(default = 8.0)]
	margin:      f32,
	/// How long the pointer rests before it shows, in ms.
	#[prop(default = 600.0)]
	delay:       f64,
	/// How long it stays once the pointer has left, in ms.
	#[prop(default = 300.0)]
	close_delay: f64,
}

/// State of a mounted [`Tooltip`] or [`HoverCard`].
#[derive(Debug)]
pub struct HoverState {
	open:        bool,
	/// The pointer pressed the trigger and has not left it since.
	pressed:     bool,
	tier:        LayerTier,
	placement:   AnchorPlacement,
	delay:       f64,
	close_delay: f64,
}

/// On the body while a tooltip has just closed.
struct Warm(bool);

/// Shows or hides the surface after `ms`, in place of what was scheduled.
fn schedule<C: RetainedComponent<State = HoverState>>(
	doc: &mut Document,
	root: NodeId,
	ms: f64,
	open: bool,
) {
	if ms <= 0.0 {
		set::<C>(doc, root, open);
	}
	// Also when set at once, which leaves nothing older to run.
	doc.debounce(root, ms, move |doc| set::<C>(doc, root, open));
}

fn set<C: RetainedComponent<State = HoverState>>(doc: &mut Document, root: NodeId, open: bool) {
	doc.update_component::<C, _>(root, |doc, state| {
		if state.open == open {
			return;
		}
		state.open = open;
		if open {
			doc.cancel_exit(root);
			doc.show_top_layer(root, state.tier, InputTrap::None);
			overlay::follow(doc, root, state.placement, AnchorSizing::Centered(Overflow::Prefer));
			doc.set_attr(root, "data-state", "open");
			return;
		}
		overlay::close(doc, root);
		if state.tier == LayerTier::Tooltip {
			let body = doc.body();
			doc.set_state(body, Warm(true));
			doc.debounce(body, WARM, move |doc| doc.set_state(body, Warm(false)));
		}
	});
}

fn mount<C: RetainedComponent<State = HoverState>>(
	doc: &mut Document,
	parent: NodeId,
	trigger: NodeId,
	state: HoverState,
) -> (NodeId, HoverState) {
	let root = doc.create(Tag::Div);
	doc.set_attr(root, "data-state", "closed");
	doc.set_attr(root, "hidden", true);
	doc.append(parent, root);

	doc.on(trigger, EventKind::PointerEnter, move |doc, _| {
		let body = doc.body();
		let warm = doc.state::<Warm>(body).is_some_and(|warm| warm.0);
		let Some(state) = doc.component_state::<C>(root) else {
			return;
		};
		let ms = if warm && state.tier == LayerTier::Tooltip {
			0.0
		} else {
			state.delay
		};
		schedule::<C>(doc, root, ms, true);
	});
	doc.on(trigger, EventKind::PointerDown, move |doc, _| {
		doc.update_component::<C, _>(root, |_, state| state.pressed = true);
		schedule::<C>(doc, root, 0.0, false);
	});
	doc.on(trigger, EventKind::KeyDown, move |doc, ev| {
		if ev.key == Some(Key::Escape) {
			schedule::<C>(doc, root, 0.0, false);
		}
	});
	for node in [trigger, root] {
		doc.on(node, EventKind::PointerLeave, move |doc, _| {
			let ms = doc.update_component::<C, _>(root, |_, state| {
				state.pressed = false;
				state.close_delay
			});
			schedule::<C>(doc, root, ms.unwrap_or(0.0), false);
		});
	}
	(root, state)
}

impl RetainedComponent for Tooltip {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = HoverState;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-tooltip", &SHEET));

	/// # Panics
	/// Without a [`Tooltip::trigger`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, HoverState) {
		let trigger = props.trigger.expect("a tooltip needs a trigger");
		let (root, state) = mount::<Self>(doc, parent, trigger, HoverState {
			open:        false,
			pressed:     false,
			tier:        LayerTier::Tooltip,
			placement:   placement(trigger, props.side, props.gap, props.margin),
			delay:       props.delay,
			close_delay: 0.0,
		});
		doc.set_attr(root, "role", "tooltip");
		doc.set_style(root, "pointer-events: none");
		// The focus a press gives comes with the press.
		doc.on(trigger, EventKind::Focus, move |doc, _| {
			if doc
				.component_state::<Self>(root)
				.is_some_and(|state| !state.pressed)
			{
				schedule::<Self>(doc, root, 0.0, true);
			}
		});
		doc.on(trigger, EventKind::Blur, move |doc, _| schedule::<Self>(doc, root, 0.0, false));
		(root, state)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut HoverState, props: Self) {
		state.follow(props.side, props.gap, props.margin);
		state.delay = props.delay;
	}

	fn render(_: &mut Document, _: NodeId, _: &mut HoverState) {}
}

impl RetainedComponent for HoverCard {
	type Action = Infallible;
	type Props<'a> = Self;
	type State = HoverState;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-hover-card", &SHEET));

	/// # Panics
	/// Without a [`HoverCard::trigger`].
	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, HoverState) {
		let trigger = props.trigger.expect("a hover card needs a trigger");
		let (root, state) = mount::<Self>(doc, parent, trigger, HoverState {
			open:        false,
			pressed:     false,
			tier:        LayerTier::Popover,
			placement:   placement(trigger, props.side, props.gap, props.margin),
			delay:       props.delay,
			close_delay: props.close_delay,
		});
		doc.on(root, EventKind::PointerEnter, move |doc, _| {
			if doc
				.component_state::<Self>(root)
				.is_some_and(|state| state.open)
			{
				schedule::<Self>(doc, root, 0.0, true);
			}
		});
		doc.on_layer_dismiss(root, move |doc| schedule::<Self>(doc, root, 0.0, false));
		(root, state)
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut HoverState, props: Self) {
		state.follow(props.side, props.gap, props.margin);
		state.delay = props.delay;
		state.close_delay = props.close_delay;
	}

	fn render(_: &mut Document, _: NodeId, _: &mut HoverState) {}
}

impl HoverState {
	/// Whether it shows.
	pub const fn is_open(&self) -> bool {
		self.open
	}

	fn follow(&mut self, prefer: Side, gap: f32, margin: f32) {
		self.placement = AnchorPlacement { prefer, gap, margin, ..self.placement };
	}
}

const fn placement(trigger: NodeId, prefer: Side, gap: f32, margin: f32) -> AnchorPlacement {
	AnchorPlacement { anchor: Anchor::Node(trigger), prefer, gap, margin }
}
