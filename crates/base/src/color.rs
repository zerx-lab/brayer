//! A color picked from an area, by its hue or by its code, without a look.

use std::{fmt, str::FromStr};

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, PointerButton, Props, RetainedComponent, Sheet, Tag,
	sheet,
};

use crate::{Button, Input, InputChange, Popover, Slider, SliderChange, group::plain_key};

/// What an arrow key moves the saturation and the brightness by.
const STEP: f64 = 0.01;

/// An opaque sRGB color. Shows and reads as `#3366ff`; `#36f` reads as well.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color {
	/// Red.
	pub r: u8,
	/// Green.
	pub g: u8,
	/// Blue.
	pub b: u8,
}

/// Text that is no [`Color`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorError;

impl fmt::Display for ColorError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str("not a color like #3366ff")
	}
}

impl std::error::Error for ColorError {}

impl fmt::Display for Color {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
	}
}

impl FromStr for Color {
	type Err = ColorError;

	fn from_str(text: &str) -> Result<Self, ColorError> {
		let text = text.trim();
		let hex = text.strip_prefix('#').unwrap_or(text);
		// A sign would parse as a number.
		if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
			return Err(ColorError);
		}
		let n = u32::from_str_radix(hex, 16).map_err(|_| ColorError)?;
		let byte = |shift: u32| (n >> shift & 0xff) as u8;
		let digit = |shift: u32| (n >> shift & 0xf) as u8 * 0x11;
		match hex.len() {
			6 => Ok(Self { r: byte(16), g: byte(8), b: byte(0) }),
			3 => Ok(Self { r: digit(8), g: digit(4), b: digit(0) }),
			_ => Err(ColorError),
		}
	}
}

/// Hue in degrees, saturation and brightness from 0 to 1. Kept beside the
/// color, for a gray has no hue to go back to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hsv {
	h: f64,
	s: f64,
	v: f64,
}

impl Hsv {
	fn rgb(self) -> Color {
		let channel = |n: f64| {
			let k = (n + self.h / 60.0) % 6.0;
			let v = self.v - self.v * self.s * k.min(4.0 - k).clamp(0.0, 1.0);
			(v * 255.0).round() as u8
		};
		Color { r: channel(5.0), g: channel(3.0), b: channel(1.0) }
	}

	/// `color`, with the hue and the saturation of `self` where it has none.
	fn with(self, color: Color) -> Self {
		let [r, g, b] = [color.r, color.g, color.b].map(|c| f64::from(c) / 255.0);
		let v = r.max(g).max(b);
		let range = v - r.min(g).min(b);
		if v == 0.0 {
			return Self { v, ..self };
		}
		if range == 0.0 {
			return Self { s: 0.0, v, ..self };
		}
		let h = if v == r {
			(g - b) / range
		} else if v == g {
			(b - r) / range + 2.0
		} else {
			(r - g) / range + 4.0
		};
		Self { h: (h * 60.0).rem_euclid(360.0), s: range / v, v }
	}
}

/// ```html
/// <div>
///   <button part="trigger"></button>
///   <div part="popup" role="dialog">
///     <div part="area" role="slider"><div part="area-thumb"></div></div>
///     <div part="hue" role="slider"><!-- Slider --></div>
///     <input part="code">
///     <div part="swatches"><button part="swatch"></button></div>
///   </div>
/// </div>
/// ```
///
/// A button that opens the ways to pick a color. `--color` on it all is the
/// color, `--hue-color` the brightest of its hue; `--x` and `--y` on the area
/// are its saturation from the left and its brightness from the top, from 0 to
/// 1; `--color` on a swatch is its own. The app paints them:
///
/// ```css
/// [part='area'] {
///   background: linear-gradient(to top, black, transparent),
///     linear-gradient(to right, white, var(--hue-color));
/// }
/// ```
///
/// Arrows move in the area. The code takes any [`Color`] as it is typed.
/// Children go in the button.
#[derive(Clone, Debug, Props)]
pub struct ColorPicker {
	/// Controls the color.
	value:         Option<Color>,
	/// The first color of an uncontrolled picker.
	default_value: Color,
	/// Colors to pick with one press.
	swatches:      Vec<Color>,
	/// Ignores clicks and leaves the Tab order.
	disabled:      bool,
	/// Accessible name.
	#[prop(into, default = "Color".to_owned())]
	label:         String,
	/// Accessible name of the area.
	#[prop(into, default = "Saturation and brightness".to_owned())]
	area_label:    String,
	/// Accessible name of the hue slider.
	#[prop(into, default = "Hue".to_owned())]
	hue_label:     String,
	/// Accessible name of the code.
	#[prop(into, default = "Color code".to_owned())]
	code_label:    String,
}

/// The user picked another color in a [`ColorPicker`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorPickerChange {
	/// The color picker.
	pub target: NodeId,
	/// The color asked for.
	pub value:  Color,
	/// Not in the middle of a drag.
	pub done:   bool,
}

/// State of a mounted [`ColorPicker`].
#[derive(Debug)]
pub struct ColorPickerState {
	trigger:  NodeId,
	popup:    NodeId,
	area:     NodeId,
	hue:      NodeId,
	code:     NodeId,
	palette:  NodeId,
	/// The buttons of `props.swatches`, by index.
	swatches: Vec<NodeId>,
	/// `swatches` are of other colors.
	stale:    bool,
	hsv:      Hsv,
	/// The area is being dragged in.
	dragging: bool,
	/// The code is being typed: it is not written over.
	typing:   bool,
	props:    ColorPicker,
}

impl ColorPicker {
	/// The color in the picker mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<Color> {
		doc.component_state::<Self>(root)
			.map(|state| state.hsv.rgb())
	}
}

/// Asks for what `to` makes of the color.
fn ask(doc: &mut Document, root: NodeId, done: bool, to: impl FnOnce(Hsv) -> Hsv) {
	let asked = doc.update_component::<ColorPicker, _>(root, |_, state| {
		let hsv = to(state.hsv);
		let value = hsv.rgb();
		let changed = value != state.hsv.rgb();
		// A hue without a color to show is kept all the same.
		if state.props.value.is_none() || !changed {
			state.hsv = hsv;
		}
		changed.then_some(value)
	});
	if let Some(Some(value)) = asked {
		doc.emit(root, ColorPickerChange { target: root, value, done });
	}
}

fn drag(doc: &mut Document, root: NodeId, ev: &Event) {
	let Some(state) = doc
		.component_state::<ColorPicker>(root)
		.filter(|state| state.dragging)
	else {
		return;
	};
	let rect = doc.rect_now(state.area).raw();
	let part = |at: f32, size: f32| f64::from((at / size.max(1.0)).clamp(0.0, 1.0));
	let (s, v) = (part(ev.x - rect.x, rect.w), 1.0 - part(ev.y - rect.y, rect.h));
	ask(doc, root, false, |hsv| Hsv { s, v, ..hsv });
}

fn end(doc: &mut Document, root: NodeId) {
	let ended = doc.update_component::<ColorPicker, _>(root, |_, state| {
		std::mem::take(&mut state.dragging).then(|| state.hsv.rgb())
	});
	if let Some(Some(value)) = ended {
		doc.release_pointer_capture();
		doc.emit(root, ColorPickerChange { target: root, value, done: true });
	}
}

fn area_key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let (s, v) = match plain_key(ev) {
		Some(Key::Left) => (-STEP, 0.0),
		Some(Key::Right) => (STEP, 0.0),
		Some(Key::Up) => (0.0, STEP),
		Some(Key::Down) => (0.0, -STEP),
		_ => return,
	};
	ev.prevent();
	ev.stop();
	ask(doc, root, true, |hsv| Hsv {
		s: (hsv.s + s).clamp(0.0, 1.0),
		v: (hsv.v + v).clamp(0.0, 1.0),
		..hsv
	});
}

impl RetainedComponent for ColorPicker {
	type Action = ColorPickerChange;
	type Props<'a> = Self;
	type State = ColorPickerState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-color-picker", &sheet!("../styles/picker.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ColorPickerState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let trigger = doc.mount_component::<Button>(root, Button::default());
		let popup = doc.mount_component::<Popover>(root, Popover::default().trigger(trigger));
		let area = doc.create(Tag::Div);
		doc.set_attr(area, "role", "slider");
		doc.set_attr(area, "tabindex", "0");
		let thumb = doc.create(Tag::Div);
		doc.append(area, thumb);
		doc.append(popup, area);
		let hue = doc.mount_component::<Slider>(popup, Slider::default().max(360.0));
		let code = doc.mount_component::<Input>(popup, Input::default());
		let palette = doc.create(Tag::Div);
		doc.append(popup, palette);
		for (node, part) in [
			(trigger, "trigger"),
			(popup, "popup"),
			(area, "area"),
			(thumb, "area-thumb"),
			(hue, "hue"),
			(code, "code"),
			(palette, "swatches"),
		] {
			doc.set_attr(node, "part", part);
		}

		doc.on(area, EventKind::PointerDown, move |doc, ev| {
			if ev.button == PointerButton::Primary {
				ev.prevent();
				ev.stop();
				doc.focus(area);
				doc.set_pointer_capture(area);
				doc.update_component::<Self, _>(root, |_, state| state.dragging = true);
				drag(doc, root, ev);
			}
		});
		doc.on(area, EventKind::PointerMove, move |doc, ev| drag(doc, root, ev));
		for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture] {
			doc.on(area, kind, move |doc, _| end(doc, root));
		}
		doc.on(area, EventKind::KeyDown, move |doc, ev| area_key(doc, root, ev));
		doc.on_action::<SliderChange>(hue, move |doc, change| {
			// Red is at both ends; the last degree stands for the end.
			let h = change.value.min(359.0);
			ask(doc, root, change.done, |hsv| Hsv { h, ..hsv });
			true
		});
		doc.on_action::<InputChange>(code, move |doc, change| {
			doc.update_component::<Self, _>(root, |_, state| state.typing = !change.submit);
			if let Ok(color) = change.value.parse() {
				ask(doc, root, true, |hsv| hsv.with(color));
			}
			true
		});
		doc.on(code, EventKind::Blur, move |doc, _| {
			doc.update_component::<Self, _>(root, |_, state| state.typing = false);
		});

		let color = props.value.unwrap_or(props.default_value);
		let hsv = Hsv { h: 0.0, s: 0.0, v: 0.0 }.with(color);
		(root, ColorPickerState {
			trigger,
			popup,
			area,
			hue,
			code,
			palette,
			swatches: Vec::new(),
			stale: true,
			hsv,
			dragging: false,
			typing: false,
			props,
		})
	}

	fn slot(_: &Document, _: NodeId, state: &ColorPickerState) -> NodeId {
		state.trigger
	}

	fn patch(doc: &mut Document, _: NodeId, state: &mut ColorPickerState, props: Self) {
		if let Some(value) = props.value
			&& value != state.hsv.rgb()
		{
			state.hsv = state.hsv.with(value);
		}
		state.stale |= state.props.swatches != props.swatches;
		if props.disabled {
			Popover::set_open(doc, state.popup, false);
		}
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut ColorPickerState) {
		if std::mem::take(&mut state.stale) {
			for swatch in state.swatches.drain(..) {
				doc.remove(swatch);
			}
			for &color in &state.props.swatches {
				let props = Button::default().label(color.to_string());
				let swatch = doc.mount_component::<Button>(state.palette, props);
				doc.set_attr(swatch, "part", "swatch");
				doc.set_style(swatch, format!("--color: {color}"));
				doc.on(swatch, EventKind::Click, move |doc, _| {
					ask(doc, root, true, |hsv| hsv.with(color));
				});
				state.swatches.push(swatch);
			}
		}
		let (hsv, props) = (state.hsv, &state.props);
		let color = hsv.rgb();
		let pure = Hsv { s: 1.0, v: 1.0, ..hsv }.rgb();
		doc.set_style(root, format!("--color: {color}; --hue-color: {pure}"));
		doc.set_style(state.area, format!("--x: {}; --y: {}", hsv.s, 1.0 - hsv.v));
		doc.set_attr(state.area, "aria-valuemin", "0");
		doc.set_attr(state.area, "aria-valuemax", "100");
		doc.set_attr(state.area, "aria-valuenow", (hsv.v * 100.0).round().to_string());
		doc.set_attr(state.area, "aria-valuetext", color.to_string());
		doc.set_attr(state.area, "data-dragging", state.dragging);
		crate::set_label(doc, state.area, Some(&props.area_label));
		let hue = Slider::default()
			.max(360.0)
			.value(hsv.h)
			.label(&props.hue_label);
		doc.patch_component::<Slider>(state.hue, hue);
		let mut code = Input::default().label(&props.code_label);
		if !state.typing {
			code = code.value(color.to_string());
		}
		doc.patch_component::<Input>(state.code, code);
		for (&swatch, &of) in state.swatches.iter().zip(&props.swatches) {
			doc.set_attr(swatch, "aria-pressed", crate::aria(of == color));
		}
		// The color itself is part of the name: it is not to be seen only.
		let button = Button::default().label(format!("{}: {color}", props.label));
		doc.patch_component::<Button>(state.trigger, button.disabled(props.disabled));
		crate::set_label(doc, state.popup, Some(&props.label));
	}
}

#[cfg(test)]
mod tests {
	use super::{Color, Hsv};

	#[test]
	fn colors_go_to_hsv_and_back() {
		let black = Hsv { h: 0.0, s: 0.0, v: 0.0 };
		for r in (0..=255).step_by(15) {
			for g in (0..=255).step_by(15) {
				for b in (0..=255).step_by(15) {
					let color = Color { r, g, b };
					assert_eq!(black.with(color).rgb(), color);
				}
			}
		}
		let blue = black.with(Color { r: 0, g: 0, b: 255 });
		assert_eq!(blue.with(Color { r: 9, g: 9, b: 9 }).h, 240.0, "a gray keeps the hue");
	}

	#[test]
	fn codes_are_read_with_three_or_six_digits() {
		let color = Color { r: 0x33, g: 0x66, b: 0xff };
		assert_eq!(" #3366FF ".parse(), Ok(color));
		assert_eq!("36f".parse(), Ok(color));
		assert_eq!(color.to_string(), "#3366ff");
		for wrong in ["", "#", "#36", "#3366f", "+366ff", "#3366fg", "红色"] {
			assert!(wrong.parse::<Color>().is_err(), "{wrong}");
		}
	}
}
