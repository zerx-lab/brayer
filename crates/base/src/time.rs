//! A time of day edited part by part, without a look.

use std::fmt;

use stencil_ui::{Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, Sheet, Tag};

use crate::group::plain_key;

/// A time of day. Shows as `09:30:00`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
	hour:   u8,
	minute: u8,
	second: u8,
}

impl Time {
	/// The time, if there is one: up to `23:59:59`.
	pub const fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
		if hour < 24 && minute < 60 && second < 60 {
			Some(Self { hour, minute, second })
		} else {
			None
		}
	}

	/// Its hour, from 0 to 23.
	pub const fn hour(self) -> u8 {
		self.hour
	}

	/// Its minute.
	pub const fn minute(self) -> u8 {
		self.minute
	}

	/// Its second.
	pub const fn second(self) -> u8 {
		self.second
	}
}

impl fmt::Display for Time {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
	}
}

/// A part of a [`TimeField`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeSegment {
	/// From 0 to 23, or 12 and 1 to 11.
	Hour,
	/// From 0 to 59.
	Minute,
	/// From 0 to 59.
	Second,
	/// AM or PM.
	Period,
}

impl TimeSegment {
	const fn name(self) -> &'static str {
		match self {
			Self::Hour => "hour",
			Self::Minute => "minute",
			Self::Second => "second",
			Self::Period => "period",
		}
	}

	/// The least and the most it shows.
	const fn range(self, twelve_hour: bool) -> (u8, u8) {
		match self {
			Self::Hour if twelve_hour => (1, 12),
			Self::Hour => (0, 23),
			Self::Minute | Self::Second => (0, 59),
			Self::Period => (0, 1),
		}
	}

	const fn get(self, time: Time, twelve_hour: bool) -> u8 {
		match self {
			Self::Hour if twelve_hour => (time.hour + 11) % 12 + 1,
			Self::Hour => time.hour,
			Self::Minute => time.minute,
			Self::Second => time.second,
			Self::Period => time.hour / 12,
		}
	}

	const fn set(self, time: Time, value: u8, twelve_hour: bool) -> Time {
		match self {
			Self::Hour if twelve_hour => Time { hour: value % 12 + time.hour / 12 * 12, ..time },
			Self::Hour => Time { hour: value, ..time },
			Self::Minute => Time { minute: value, ..time },
			Self::Second => Time { second: value, ..time },
			Self::Period => Time { hour: time.hour % 12 + value * 12, ..time },
		}
	}
}

/// ```html
/// <div role="group">
///   <span part="segment" role="spinbutton" data-segment="hour">09</span>
///   <span part="separator">:</span>
///   <span part="segment" role="spinbutton" data-segment="minute">30</span>
/// </div>
/// ```
///
/// Each segment is a Tab stop; style the current one with `:focus`. Left and
/// Right move between them. Up and Down step one around its ends and leave the
/// others alone. Digits type it and go on once no more fit, `a` and `p` set
/// AM or PM, Backspace and Delete start it over.
#[derive(Clone, Debug, Props)]
pub struct TimeField {
	/// Controls the time.
	value:         Option<Time>,
	/// The first time of an uncontrolled field.
	default_value: Time,
	/// Has seconds. Fixed at mount.
	seconds:       bool,
	/// Counts hours to 12, with AM and PM. Fixed at mount.
	twelve_hour:   bool,
	/// Takes no input and leaves the Tab order.
	disabled:      bool,
	/// Writes a segment's accessible name.
	#[prop(default = |segment| segment.name().to_owned())]
	segment_label: fn(TimeSegment) -> String,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user changed the time in a [`TimeField`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeFieldChange {
	/// The field.
	pub target: NodeId,
	/// The time asked for.
	pub value:  Time,
}

/// State of a mounted [`TimeField`].
#[derive(Debug)]
pub struct TimeFieldState {
	segments: Vec<(TimeSegment, NodeId)>,
	value:    Time,
	/// The first digit typed into the focused segment, while a second fits.
	typed:    Option<u8>,
	props:    TimeField,
}

impl TimeField {
	/// The time in the field mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<Time> {
		doc.component_state::<Self>(root).map(|state| state.value)
	}
}

/// What a key does to the segment it is pressed in.
enum Edit {
	Set(TimeSegment, u8),
	/// Goes this many segments on.
	Move(isize),
	/// A digit, which may also go on.
	Digit(u8),
}

fn key(doc: &mut Document, root: NodeId, index: usize, ev: &mut Event) {
	let Some(state) = doc
		.component_state::<TimeField>(root)
		.filter(|state| !state.props.disabled)
	else {
		return;
	};
	let segment = state.segments[index].0;
	let twelve = state.props.twelve_hour;
	let (min, max) = segment.range(twelve);
	let now = segment.get(state.value, twelve);
	let edit = match plain_key(ev) {
		Some(Key::Up) => Edit::Set(segment, if now >= max { min } else { now + 1 }),
		Some(Key::Down) => Edit::Set(segment, if now <= min { max } else { now - 1 }),
		Some(Key::Home) => Edit::Set(segment, min),
		Some(Key::End) => Edit::Set(segment, max),
		// Midnight is 12 AM.
		Some(Key::Backspace | Key::Delete) => Edit::Set(
			segment,
			if segment == TimeSegment::Hour && twelve {
				12
			} else {
				min
			},
		),
		Some(Key::Left) => Edit::Move(-1),
		Some(Key::Right) => Edit::Move(1),
		Some(Key::Char(c)) if twelve && matches!(c, 'a' | 'A') => Edit::Set(TimeSegment::Period, 0),
		Some(Key::Char(c)) if twelve && matches!(c, 'p' | 'P') => Edit::Set(TimeSegment::Period, 1),
		Some(Key::Char(c)) if segment != TimeSegment::Period && c.is_ascii_digit() => {
			Edit::Digit(c as u8 - b'0')
		},
		_ => return,
	};
	ev.prevent();
	ev.stop();
	let changed = doc.update_component::<TimeField, _>(root, |doc, state| {
		let typed = state.typed.take();
		let (segment, value, go) = match edit {
			Edit::Set(segment, value) => (segment, value, 0),
			Edit::Move(by) => (segment, now, by),
			Edit::Digit(digit) => {
				let both = typed.map(|first| first * 10 + digit);
				let value = both.filter(|&n| n >= min && n <= max).unwrap_or(digit);
				let done = value != digit || both == Some(digit) || digit * 10 > max;
				if !done {
					state.typed = Some(digit);
				}
				// A leading zero alone is no hour of twelve.
				(segment, if value < min { now } else { value }, isize::from(done))
			},
		};
		if let Some(&(_, next)) = index
			.checked_add_signed(go)
			.filter(|&next| next != index)
			.and_then(|next| state.segments.get(next))
		{
			doc.focus(next);
		}
		let value = segment.set(state.value, value, twelve);
		let changed = value != state.value;
		if state.props.value.is_none() {
			state.value = value;
		}
		changed.then_some(value)
	});
	if let Some(Some(value)) = changed {
		doc.emit(root, TimeFieldChange { target: root, value });
	}
}

impl RetainedComponent for TimeField {
	type Action = TimeFieldChange;
	type Props<'a> = Self;
	type State = TimeFieldState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, TimeFieldState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "group");
		doc.append(parent, root);
		let mut kinds = vec![TimeSegment::Hour, TimeSegment::Minute];
		if props.seconds {
			kinds.push(TimeSegment::Second);
		}
		if props.twelve_hour {
			kinds.push(TimeSegment::Period);
		}
		let segments = kinds
			.into_iter()
			.enumerate()
			.map(|(index, segment)| {
				if index > 0 {
					let separator = doc.create(Tag::Span);
					doc.set_attr(separator, "part", "separator");
					doc.set_attr(separator, "aria-hidden", "true");
					let period = segment == TimeSegment::Period;
					doc.append_text(separator, if period { " " } else { ":" });
					doc.append(root, separator);
				}
				let node = doc.create(Tag::Span);
				doc.set_attr(node, "part", "segment");
				doc.set_attr(node, "role", "spinbutton");
				doc.set_attr(node, "data-segment", segment.name());
				doc.append(root, node);
				doc.on(node, EventKind::KeyDown, move |doc, ev| key(doc, root, index, ev));
				doc.on(node, EventKind::Blur, move |doc, _| {
					doc.update_component::<Self, _>(root, |_, state| state.typed = None);
				});
				(segment, node)
			})
			.collect();
		let value = props.value.unwrap_or(props.default_value);
		(root, TimeFieldState { segments, value, typed: None, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut TimeFieldState, props: Self) {
		let Self { seconds, twelve_hour, .. } = state.props;
		state.value = props.value.unwrap_or(state.value);
		state.props = Self { seconds, twelve_hour, ..props };
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut TimeFieldState) {
		let TimeFieldState { value, ref props, .. } = *state;
		for &(segment, node) in &state.segments {
			let now = segment.get(value, props.twelve_hour);
			let (min, max) = segment.range(props.twelve_hour);
			let text = match (segment, now) {
				(TimeSegment::Period, 0) => "AM".to_owned(),
				(TimeSegment::Period, _) => "PM".to_owned(),
				_ => format!("{now:02}"),
			};
			doc.set_attr(node, "aria-valuetext", text.clone());
			doc.set_text(node, &text);
			doc.set_attr(node, "aria-valuenow", now.to_string());
			doc.set_attr(node, "aria-valuemin", min.to_string());
			doc.set_attr(node, "aria-valuemax", max.to_string());
			doc.set_attr(node, "aria-label", (props.segment_label)(segment));
			doc.set_attr(node, "aria-disabled", crate::aria(props.disabled));
			if props.disabled {
				doc.remove_attr(node, "tabindex");
			} else {
				doc.set_attr(node, "tabindex", "0");
			}
		}
		doc.set_attr(root, "data-disabled", props.disabled);
		crate::set_label(doc, root, props.label.as_deref());
	}
}
