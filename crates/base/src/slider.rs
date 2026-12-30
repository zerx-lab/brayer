//! A number picked by dragging, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, PointerButton, Props, RetainedComponent, Sheet, Tag,
};

use crate::group::plain_key;

/// Steps Page Up and Page Down move by.
const PAGE: f64 = 10.0;

/// ```html
/// <div role="slider">
///   <div part="track"><div part="range"></div></div>
///   <div part="thumb"></div>
/// </div>
/// ```
///
/// `--value` on it is where the value is, from 0 to 1, for the app's CSS to
/// place the parts: `left: calc(var(--value) * 100%)`. A press anywhere on it
/// starts a drag. It has `data-dragging` meanwhile.
#[derive(Clone, Debug, Props)]
pub struct Slider {
	/// Controls the value.
	value:         Option<f64>,
	/// The first value of an uncontrolled slider.
	default_value: f64,
	/// The least it can be.
	min:           f64,
	/// The most it can be.
	#[prop(default = 100.0)]
	max:           f64,
	/// What it moves by, from `min`.
	#[prop(default = 1.0)]
	step:          f64,
	/// Runs from the bottom to the top.
	vertical:      bool,
	/// Ignores input and leaves the Tab order.
	disabled:      bool,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user moved a [`Slider`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderChange {
	/// The slider.
	pub target: NodeId,
	/// The value asked for.
	pub value:  f64,
	/// The drag ended, or a key was pressed: time for what is slow.
	pub done:   bool,
}

/// State of a mounted [`Slider`].
#[derive(Debug)]
pub struct SliderState {
	value: f64,
	/// The value last asked for in the drag under way.
	drag:  Option<f64>,
	props: Slider,
}

/// The nearest value to `value` a whole number of steps from `min`, without
/// the noise of adding fractions.
pub fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
	let from = if min.is_finite() { min } else { 0.0 };
	let value = if step > 0.0 {
		from + ((value - from) / step).round() * step
	} else {
		value
	};
	((value * 1e9).round() / 1e9).clamp(min, max.max(min))
}

impl Slider {
	/// The value of the slider mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<f64> {
		doc.component_state::<Self>(root).map(|state| state.value)
	}

	fn snap(&self, value: f64) -> f64 {
		snap(value, self.min, self.max, self.step)
	}
}

/// Asks for `value`; returns whether it is another than was asked for last.
fn ask(doc: &mut Document, root: NodeId, value: f64) -> Option<(f64, bool)> {
	doc.update_component::<Slider, _>(root, |_, state| {
		let value = state.props.snap(value);
		let changed = value != state.drag.unwrap_or(state.value);
		if state.drag.is_some() {
			state.drag = Some(value);
		}
		if state.props.value.is_none() {
			state.value = value;
		}
		(value, changed)
	})
}

fn drag(doc: &mut Document, root: NodeId, ev: &Event) {
	let Some(state) = doc
		.component_state::<Slider>(root)
		.filter(|state| state.drag.is_some())
	else {
		return;
	};
	let Slider { min, max, vertical, .. } = state.props;
	let rect = doc.rect_now(root).raw();
	let part = if vertical {
		1.0 - (ev.y - rect.y) / rect.h.max(1.0)
	} else {
		(ev.x - rect.x) / rect.w.max(1.0)
	};
	let value = min + f64::from(part.clamp(0.0, 1.0)) * (max - min);
	if let Some((value, true)) = ask(doc, root, value) {
		doc.emit(root, SliderChange { target: root, value, done: false });
	}
}

fn end(doc: &mut Document, root: NodeId) {
	let asked = doc.update_component::<Slider, _>(root, |_, state| state.drag.take());
	if let Some(Some(value)) = asked {
		doc.release_pointer_capture();
		doc.emit(root, SliderChange { target: root, value, done: true });
	}
}

fn key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(state) = doc
		.component_state::<Slider>(root)
		.filter(|state| !state.props.disabled && state.drag.is_none())
	else {
		return;
	};
	let value = state.value;
	let Slider { min, max, step, .. } = state.props;
	let next = match plain_key(ev) {
		Some(Key::Left | Key::Down) => value - step,
		Some(Key::Right | Key::Up) => value + step,
		Some(Key::PageDown) => step.mul_add(-PAGE, value),
		Some(Key::PageUp) => step.mul_add(PAGE, value),
		Some(Key::Home) => min,
		Some(Key::End) => max,
		_ => return,
	};
	ev.prevent();
	ev.stop();
	if let Some((value, true)) = ask(doc, root, next) {
		doc.emit(root, SliderChange { target: root, value, done: true });
	}
}

impl RetainedComponent for Slider {
	type Action = SliderChange;
	type Props<'a> = Self;
	type State = SliderState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, SliderState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "slider");
		let [track, range, thumb] = ["track", "range", "thumb"].map(|part| {
			let node = doc.create(Tag::Div);
			doc.set_attr(node, "part", part);
			node
		});
		doc.append(track, range);
		doc.append(root, track);
		doc.append(root, thumb);
		doc.append(parent, root);

		doc.on(root, EventKind::PointerDown, move |doc, ev| {
			if ev.button != PointerButton::Primary {
				return;
			}
			let started = doc.update_component::<Self, _>(root, |_, state| {
				if !state.props.disabled {
					state.drag = Some(state.value);
				}
				!state.props.disabled
			});
			if started == Some(true) {
				ev.prevent();
				ev.stop();
				doc.focus(root);
				doc.set_pointer_capture(root);
				drag(doc, root, ev);
			}
		});
		doc.on(root, EventKind::PointerMove, move |doc, ev| drag(doc, root, ev));
		for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
			doc.on(root, kind, move |doc, _| end(doc, root));
		}
		doc.on(root, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		let value = props.snap(props.value.unwrap_or(props.default_value));
		(root, SliderState { value, drag: None, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut SliderState, props: Self) {
		state.value = props.snap(props.value.unwrap_or(state.value));
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut SliderState) {
		let SliderState { value, drag, ref props } = *state;
		let room = props.max - props.min;
		let part = if room > 0.0 {
			(value - props.min) / room
		} else {
			0.0
		};
		doc.set_style(root, format!("--value: {part}"));
		doc.set_attr(root, "aria-valuemin", props.min.to_string());
		doc.set_attr(root, "aria-valuemax", props.max.to_string());
		doc.set_attr(root, "aria-valuenow", value.to_string());
		let orientation = if props.vertical {
			"vertical"
		} else {
			"horizontal"
		};
		doc.set_attr(root, "aria-orientation", orientation);
		doc.set_attr(root, "data-dragging", drag.is_some());
		doc.set_attr(root, "aria-disabled", crate::aria(props.disabled));
		doc.set_attr(root, "tabindex", if props.disabled { "-1" } else { "0" });
		crate::set_label(doc, root, props.label.as_deref());
	}
}
