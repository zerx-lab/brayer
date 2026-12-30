//! Text, numbers and codes typed by the user, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, Sheet, Tag, sheet,
};

use crate::{Button, group::plain_key, slider::snap};

/// `<input>`, or `<textarea>` with [`Input::multiline`].
///
/// Given a `value` it shows that after each patch; between them it shows what
/// is typed.
#[derive(Clone, Debug, Props)]
pub struct Input {
	/// Sets the text.
	#[prop(into)]
	value:         Option<String>,
	/// The first text of an uncontrolled input.
	#[prop(into)]
	default_value: String,
	/// Shown while it is empty.
	#[prop(into)]
	placeholder:   String,
	/// Takes several lines; Enter starts one. Fixed at mount.
	multiline:     bool,
	/// Takes no input and leaves the Tab order.
	disabled:      bool,
	/// Marks the text as wrong: `aria-invalid`.
	invalid:       bool,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user edited an [`Input`], or pressed Enter in one of a single line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputChange {
	/// The input.
	pub target: NodeId,
	/// Its text.
	pub value:  String,
	/// Enter was pressed.
	pub submit: bool,
}

/// ```html
/// <div>
///   <button part="decrement"></button>
///   <input part="input" role="spinbutton">
///   <button part="increment"></button>
/// </div>
/// ```
///
/// The app fills the buttons. What is typed counts on Enter or when focus
/// leaves; text that is no number goes back to the last one. Up and Down step.
#[derive(Clone, Debug, Props)]
pub struct NumberInput {
	/// Controls the value.
	value:         Option<f64>,
	/// The first value of an uncontrolled input.
	default_value: f64,
	/// The least it can be.
	#[prop(default = f64::NEG_INFINITY)]
	min:           f64,
	/// The most it can be.
	#[prop(default = f64::INFINITY)]
	max:           f64,
	/// What the buttons and arrow keys move by.
	#[prop(default = 1.0)]
	step:          f64,
	/// Takes no input and leaves the Tab order.
	disabled:      bool,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
	/// Accessible name of the button that takes a step down.
	#[prop(into, default = "Decrease".to_owned())]
	decrement:     String,
	/// Accessible name of the button that takes a step up.
	#[prop(into, default = "Increase".to_owned())]
	increment:     String,
}

/// The user changed a [`NumberInput`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberInputChange {
	/// The input.
	pub target: NodeId,
	/// The value asked for.
	pub value:  f64,
}

/// State of a mounted [`NumberInput`].
#[derive(Debug)]
pub struct NumberInputState {
	input:   NodeId,
	buttons: [NodeId; 2],
	value:   f64,
	props:   NumberInput,
}

/// ```html
/// <div>
///   <input part="input">
///   <div part="slot">1</div>
/// </div>
/// ```
///
/// A code of a few digits. The input lies unseen over the slots, so that
/// pasting and a phone's code suggestions work. `data-state` of a slot is
/// `filled`, `active` (the next to type) or `empty`.
#[derive(Clone, Debug, Props)]
pub struct OtpInput {
	/// How many digits it has. Fixed at mount.
	#[prop(default = 6)]
	length:   usize,
	/// Takes no input and leaves the Tab order.
	disabled: bool,
	/// Marks the code as wrong: `aria-invalid`.
	invalid:  bool,
	/// Accessible name.
	#[prop(into)]
	label:    Option<String>,
}

/// The user edited an [`OtpInput`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtpInputChange {
	/// The input.
	pub target:   NodeId,
	/// The digits so far.
	pub value:    String,
	/// Every digit is there.
	pub complete: bool,
}

/// State of a mounted [`OtpInput`].
#[derive(Debug)]
pub struct OtpInputState {
	input: NodeId,
	slots: Vec<NodeId>,
	props: OtpInput,
}

impl Input {
	/// The text of the input mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> &str {
		doc.input_value(root)
	}
}

impl RetainedComponent for Input {
	type Action = InputChange;
	type Props<'a> = Self;
	type State = Self;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-input", &crate::button::RESET));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, Self) {
		let root = doc.create(if props.multiline {
			Tag::Textarea
		} else {
			Tag::Input
		});
		doc.append(parent, root);
		doc.set_input_value(root, props.value.as_ref().unwrap_or(&props.default_value));
		doc.on(root, EventKind::Input, move |doc, _| {
			let value = doc.input_value(root).to_owned();
			doc.emit(root, InputChange { target: root, value, submit: false });
		});
		if !props.multiline {
			doc.on(root, EventKind::KeyDown, move |doc, ev| {
				if plain_key(ev) == Some(Key::Enter) && !ev.repeat {
					let value = doc.input_value(root).to_owned();
					doc.emit(root, InputChange { target: root, value, submit: true });
				}
			});
		}
		(root, props)
	}

	fn patch(doc: &mut Document, root: NodeId, state: &mut Self, props: Self) {
		if let Some(value) = &props.value
			&& doc.input_value(root) != value
		{
			doc.set_input_value(root, value);
		}
		*state = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut Self) {
		doc.set_attr(root, "placeholder", state.placeholder.clone());
		doc.set_attr(root, "disabled", state.disabled);
		doc.set_attr(root, "aria-invalid", crate::aria(state.invalid));
		crate::set_label(doc, root, state.label.as_deref());
	}
}

impl NumberInput {
	/// The value of the input mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<f64> {
		doc.component_state::<Self>(root).map(|state| state.value)
	}
}

/// Asks for what `to` makes of the value; the text shows the value again.
fn ask(doc: &mut Document, root: NodeId, to: impl FnOnce(&NumberInputState, f64) -> f64) {
	let changed = doc.update_component::<NumberInput, _>(root, |doc, state| {
		// A step goes on from what is typed.
		let typed = doc.input_value(state.input).trim().parse::<f64>();
		let from = typed.ok().filter(|n| n.is_finite()).unwrap_or(state.value);
		let NumberInput { min, max, .. } = state.props;
		let value = to(state, from).clamp(min, max.max(min));
		let changed = value != state.value;
		if state.props.value.is_none() {
			state.value = value;
		}
		changed.then_some(value)
	});
	if let Some(Some(value)) = changed {
		doc.emit(root, NumberInputChange { target: root, value });
	}
}

fn step(doc: &mut Document, root: NodeId, steps: f64) {
	ask(doc, root, |state, value| {
		let NumberInput { min, max, step, .. } = state.props;
		snap(step.mul_add(steps, value), min, max, step)
	});
}

fn number_key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	match plain_key(ev) {
		Some(Key::Up) => step(doc, root, 1.0),
		Some(Key::Down) => step(doc, root, -1.0),
		Some(Key::Enter) => ask(doc, root, |_, value| value),
		_ => return,
	}
	ev.prevent();
	ev.stop();
}

impl RetainedComponent for NumberInput {
	type Action = NumberInputChange;
	type Props<'a> = Self;
	type State = NumberInputState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-number-input", &sheet!("../styles/number.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, NumberInputState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let less = doc.mount_component::<Button>(root, Button::default());
		let input = doc.create(Tag::Input);
		doc.append(root, input);
		let more = doc.mount_component::<Button>(root, Button::default());
		for (node, part) in [(less, "decrement"), (input, "input"), (more, "increment")] {
			doc.set_attr(node, "part", part);
		}
		doc.set_attr(input, "role", "spinbutton");
		for (button, steps) in [(less, -1.0), (more, 1.0)] {
			// The arrow keys do the same from the input.
			doc.set_attr(button, "tabindex", "-1");
			doc.on(button, EventKind::Click, move |doc, _| step(doc, root, steps));
		}
		doc.on(input, EventKind::KeyDown, move |doc, ev| number_key(doc, root, ev));
		doc.on(input, EventKind::Blur, move |doc, _| ask(doc, root, |_, value| value));
		let value = props
			.value
			.unwrap_or(props.default_value)
			.clamp(props.min, props.max);
		(root, NumberInputState { input, buttons: [less, more], value, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut NumberInputState, props: Self) {
		state.value = props
			.value
			.unwrap_or(state.value)
			.clamp(props.min, props.max);
		state.props = props;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut NumberInputState) {
		let NumberInputState { input, buttons: [less, more], value, ref props } = *state;
		let text = value.to_string();
		if doc.input_value(input) != text {
			doc.set_input_value(input, &text);
		}
		doc.set_attr(input, "aria-valuenow", text);
		for (name, bound) in [("aria-valuemin", props.min), ("aria-valuemax", props.max)] {
			if bound.is_finite() {
				doc.set_attr(input, name, bound.to_string());
			} else {
				doc.remove_attr(input, name);
			}
		}
		doc.set_attr(input, "disabled", props.disabled);
		crate::set_label(doc, input, props.label.as_deref());
		for (button, label, end) in [
			(less, &props.decrement, value <= props.min),
			(more, &props.increment, value >= props.max),
		] {
			let button_props = Button::default()
				.label(label)
				.disabled(props.disabled || end);
			doc.patch_component::<Button>(button, button_props);
		}
	}
}

impl OtpInput {
	/// The digits typed into the input mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> &str {
		doc.component_state::<Self>(root)
			.map_or("", |state| doc.input_value(state.input))
	}

	/// Replaces the digits in the input mounted at `root`, such as with none
	/// after a wrong code. Reports nothing.
	pub fn set_value(doc: &mut Document, root: NodeId, value: &str) {
		doc.update_component::<Self, _>(root, |doc, state| doc.set_input_value(state.input, value));
	}
}

impl RetainedComponent for OtpInput {
	type Action = OtpInputChange;
	type Props<'a> = Self;
	type State = OtpInputState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-otp-input", &sheet!("../styles/otp.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, OtpInputState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let input = doc.create(Tag::Input);
		doc.set_attr(input, "part", "input");
		doc.set_attr(input, "inputmode", "numeric");
		doc.set_attr(input, "autocomplete", "one-time-code");
		doc.append(root, input);
		let slots = (0..props.length)
			.map(|_| {
				let slot = doc.create(Tag::Div);
				doc.set_attr(slot, "part", "slot");
				doc.set_attr(slot, "aria-hidden", "true");
				doc.append(root, slot);
				slot
			})
			.collect();
		let length = props.length;
		doc.on(input, EventKind::Input, move |doc, _| {
			let typed = doc.input_value(input);
			let value: String = typed
				.chars()
				.filter(char::is_ascii_digit)
				.take(length)
				.collect();
			if value != typed {
				doc.set_input_value(input, &value);
			}
			doc.update_component::<Self, _>(root, |_, _| ());
			let complete = value.len() == length;
			doc.emit(root, OtpInputChange { target: root, value, complete });
		});
		for kind in [EventKind::Focus, EventKind::Blur] {
			doc.on(input, kind, move |doc, _| {
				doc.update_component::<Self, _>(root, |_, _| ());
			});
		}
		(root, OtpInputState { input, slots, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut OtpInputState, props: Self) {
		state.props = props;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut OtpInputState) {
		let input = state.input;
		let value = doc.input_value(input).to_owned();
		let focused = doc.focused() == Some(input);
		for (i, &slot) in state.slots.iter().enumerate() {
			let digit = value.get(i..=i).unwrap_or_default();
			doc.set_text(slot, digit);
			let data = match digit {
				"" if focused && i == value.len() => "active",
				"" => "empty",
				_ => "filled",
			};
			doc.set_attr(slot, "data-state", data);
		}
		doc.set_attr(input, "disabled", state.props.disabled);
		doc.set_attr(input, "aria-invalid", crate::aria(state.props.invalid));
		crate::set_label(doc, input, state.props.label.as_deref());
	}
}
