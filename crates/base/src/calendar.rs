//! A month of days to choose from, and a button that opens one, without a look.

use std::fmt;

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, Sheet, Tag, sheet,
};

use crate::{Button, Popover, PopoverChange, group::plain_key};

/// Days shown: six weeks hold any month.
const DAYS: i64 = 42;

const MONTHS: [&str; 12] = [
	"January",
	"February",
	"March",
	"April",
	"May",
	"June",
	"July",
	"August",
	"September",
	"October",
	"November",
	"December",
];
const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

/// A day of the Gregorian calendar. Shows as `2026-08-12`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
	year:  i32,
	month: u8,
	day:   u8,
}

impl Date {
	/// The day, if there is one: `month` and `day` count from 1.
	pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
		if month >= 1 && month <= 12 && day >= 1 && day <= days_in(year, month) {
			Some(Self { year, month, day })
		} else {
			None
		}
	}

	/// Its year.
	pub const fn year(self) -> i32 {
		self.year
	}

	/// Its month, from 1.
	pub const fn month(self) -> u8 {
		self.month
	}

	/// Its day of the month, from 1.
	pub const fn day(self) -> u8 {
		self.day
	}

	/// Its day of the week: 0 is Monday, 6 Sunday.
	pub const fn weekday(self) -> u8 {
		(self.to_days() + 3).rem_euclid(7) as u8
	}

	/// The day `days` later, or earlier if negative.
	#[must_use]
	pub const fn add_days(self, days: i64) -> Self {
		Self::from_days(self.to_days() + days)
	}

	/// The same day `months` later, or the last of a shorter month.
	#[must_use]
	pub const fn add_months(self, months: i32) -> Self {
		let at = self.year * 12 + self.month as i32 - 1 + months;
		let (year, month) = (at.div_euclid(12), at.rem_euclid(12) as u8 + 1);
		let last = days_in(year, month);
		Self { year, month, day: if self.day < last { self.day } else { last } }
	}

	const fn first_of_month(self) -> Self {
		Self { day: 1, ..self }
	}

	/// Days since 1970-01-01. Years start in March here, so that a leap day
	/// ends one.
	const fn to_days(self) -> i64 {
		let year = self.year as i64 - (self.month <= 2) as i64;
		let era = year.div_euclid(400);
		let of_era = year.rem_euclid(400);
		let month = (self.month as i64 + 9) % 12;
		let of_year = (153 * month + 2) / 5 + self.day as i64 - 1;
		era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
	}

	const fn from_days(days: i64) -> Self {
		let days = days + 719_468;
		let era = days.div_euclid(146_097);
		let of_era = days.rem_euclid(146_097);
		let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
		let of_year = of_era - (365 * year + year / 4 - year / 100);
		let shifted = (5 * of_year + 2) / 153;
		let day = (of_year - (153 * shifted + 2) / 5 + 1) as u8;
		let month = ((shifted + 2) % 12 + 1) as u8;
		Self { year: (year + era * 400 + (month <= 2) as i64) as i32, month, day }
	}
}

const fn days_in(year: i32, month: u8) -> u8 {
	match month {
		2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
		2 => 28,
		4 | 6 | 9 | 11 => 30,
		_ => 31,
	}
}

impl fmt::Display for Date {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
	}
}

fn month_title(date: Date) -> String {
	format!("{} {}", MONTHS[usize::from(date.month) - 1], date.year)
}

fn day_label(date: Date) -> String {
	format!("{} {}, {}", MONTHS[usize::from(date.month) - 1], date.day, date.year)
}

fn weekday_name(weekday: u8) -> String {
	WEEKDAYS[usize::from(weekday)].to_owned()
}

/// ```html
/// <div role="group">
///   <div part="header">
///     <button part="previous"></button>
///     <div part="title"></div>
///     <button part="next"></button>
///   </div>
///   <div part="grid" role="grid">
///     <div part="week" role="row"><span part="weekday"></span></div>
///     <div part="week" role="row"><button part="day" role="gridcell"></button></div>
///   </div>
/// </div>
/// ```
///
/// The previous and next buttons read `‹` and `›`. A day has `data-state`
/// `checked` or `unchecked`, `data-today`, `data-outside` when it is of
/// another month, and `aria-disabled` when it cannot be chosen.
///
/// The days are one Tab stop. Arrows move by a day and a week, Home and End
/// within the week, Page Up and Page Down by a month; Enter and Space choose.
#[derive(Clone, Debug, Props)]
pub struct Calendar {
	/// Controls the chosen day.
	value:         Option<Date>,
	/// The first choice of an uncontrolled calendar.
	default_value: Option<Date>,
	/// Marked, and shown first when nothing is chosen. The app knows the
	/// user's time zone.
	today:         Option<Date>,
	/// The first day that can be chosen.
	min:           Option<Date>,
	/// The last day that can be chosen.
	max:           Option<Date>,
	/// Whether a day between them cannot be chosen.
	#[prop(default = |_| false)]
	blocked:       fn(Date) -> bool,
	/// The day a week starts with: 0 is Monday, 6 Sunday.
	week_start:    u8,
	/// Writes the month above the days.
	#[prop(default = month_title)]
	title:         fn(Date) -> String,
	/// Writes a day's accessible name.
	#[prop(default = day_label)]
	day_label:     fn(Date) -> String,
	/// Writes the head of a column, 0 being Monday.
	#[prop(default = weekday_name)]
	weekday:       fn(u8) -> String,
	/// Accessible name of the previous button.
	#[prop(into, default = "Previous month".to_owned())]
	previous:      String,
	/// Accessible name of the next button.
	#[prop(into, default = "Next month".to_owned())]
	next:          String,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user chose a day of a [`Calendar`], perhaps the chosen one again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarChange {
	/// The calendar.
	pub target: NodeId,
	/// The day.
	pub value:  Date,
}

/// State of a mounted [`Calendar`].
#[derive(Debug)]
pub struct CalendarState {
	title:    NodeId,
	/// The buttons that turn the month.
	turns:    [NodeId; 2],
	weekdays: Vec<NodeId>,
	days:     Vec<NodeId>,
	value:    Option<Date>,
	/// The day Tab stops at; its month shows.
	cursor:   Date,
	props:    Calendar,
}

impl Calendar {
	/// The day chosen in the calendar mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<Date> {
		doc.component_state::<Self>(root)?.value
	}

	/// Shows the chosen day, else today, in the calendar mounted at `root` and
	/// moves focus to it.
	pub fn focus(doc: &mut Document, root: NodeId) {
		if let Some(state) = doc.component_state::<Self>(root) {
			let day = state.value.or(state.props.today).unwrap_or(state.cursor);
			move_to(doc, root, day, true);
		}
	}

	fn clamp(&self, date: Date) -> Date {
		let date = self.min.map_or(date, |min| date.max(min));
		self.max.map_or(date, |max| date.min(max))
	}

	fn takes(&self, date: Date) -> bool {
		self.clamp(date) == date && !(self.blocked)(date)
	}

	/// The first day shown with `cursor`'s month.
	const fn start(&self, cursor: Date) -> Date {
		let first = cursor.first_of_month();
		let before = (first.weekday() + 7 - self.week_start % 7) % 7;
		first.add_days(-(before as i64))
	}
}

/// Makes `day` the Tab stop and shows its month.
fn move_to(doc: &mut Document, root: NodeId, day: Date, focus: bool) {
	doc.update_component::<Calendar, _>(root, |doc, state| {
		state.cursor = state.props.clamp(day);
		if focus {
			let start = state.props.start(state.cursor);
			let index = state.cursor.to_days() - start.to_days();
			doc.focus(state.days[index as usize]);
		}
	});
}

fn choose(doc: &mut Document, root: NodeId, index: i64) {
	let chosen = doc.update_component::<Calendar, _>(root, |_, state| {
		let day = state.props.start(state.cursor).add_days(index);
		if !state.props.takes(day) {
			return None;
		}
		if state.props.value.is_none() {
			state.value = Some(day);
		}
		Some(day)
	});
	if let Some(Some(value)) = chosen {
		// A day of another month turns to it.
		move_to(doc, root, value, true);
		doc.emit(root, CalendarChange { target: root, value });
	}
}

fn day_key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(state) = doc.component_state::<Calendar>(root) else {
		return;
	};
	let at = state.cursor;
	let of_week = i64::from((at.weekday() + 7 - state.props.week_start % 7) % 7);
	let day = match plain_key(ev) {
		Some(Key::Left) => at.add_days(-1),
		Some(Key::Right) => at.add_days(1),
		Some(Key::Up) => at.add_days(-7),
		Some(Key::Down) => at.add_days(7),
		Some(Key::Home) => at.add_days(-of_week),
		Some(Key::End) => at.add_days(6 - of_week),
		Some(Key::PageUp) => at.add_months(-1),
		Some(Key::PageDown) => at.add_months(1),
		_ => return,
	};
	ev.prevent();
	ev.stop();
	move_to(doc, root, day, true);
}

fn div(doc: &mut Document, parent: NodeId, part: &'static str) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_attr(node, "part", part);
	doc.append(parent, node);
	node
}

impl RetainedComponent for Calendar {
	type Action = CalendarChange;
	type Props<'a> = Self;
	type State = CalendarState;

	const SHEET: Option<(&'static str, &'static Sheet)> = None;

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, CalendarState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "group");
		doc.append(parent, root);
		let header = div(doc, root, "header");
		let previous = doc.mount_component::<Button>(header, Button::default());
		let title = div(doc, header, "title");
		doc.set_attr(title, "aria-live", "polite");
		let next = doc.mount_component::<Button>(header, Button::default());
		for (button, part, text, months) in [(previous, "previous", "‹", -1), (next, "next", "›", 1)]
		{
			doc.set_attr(button, "part", part);
			doc.append_text(button, text);
			doc.on(button, EventKind::Click, move |doc, _| {
				if let Some(state) = doc.component_state::<Self>(root) {
					let day = state.cursor.add_months(months);
					move_to(doc, root, day, false);
				}
			});
		}

		let grid = div(doc, root, "grid");
		doc.set_attr(grid, "role", "grid");
		let heads = div(doc, grid, "week");
		doc.set_attr(heads, "role", "row");
		let weekdays = (0..7)
			.map(|_| {
				let head = doc.create(Tag::Span);
				doc.set_attr(head, "part", "weekday");
				doc.set_attr(head, "role", "columnheader");
				doc.append(heads, head);
				head
			})
			.collect();
		let mut week = heads;
		let days = (0..DAYS)
			.map(|index| {
				if index % 7 == 0 {
					week = div(doc, grid, "week");
					doc.set_attr(week, "role", "row");
				}
				let day = doc.mount_component::<Button>(week, Button::default());
				doc.set_attr(day, "part", "day");
				doc.set_attr(day, "role", "gridcell");
				doc.on(day, EventKind::Click, move |doc, _| choose(doc, root, index));
				day
			})
			.collect();
		doc.on(grid, EventKind::KeyDown, move |doc, ev| day_key(doc, root, ev));

		let value = props.value.or(props.default_value);
		let epoch = Date { year: 1970, month: 1, day: 1 };
		let cursor = props.clamp(value.or(props.today).unwrap_or(epoch));
		(root, CalendarState { title, turns: [previous, next], weekdays, days, value, cursor, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut CalendarState, props: Self) {
		if props.value.is_some() && props.value != state.value {
			state.value = props.value;
			state.cursor = props.value.unwrap_or(state.cursor);
		}
		state.cursor = props.clamp(state.cursor);
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut CalendarState) {
		let CalendarState { cursor, value, ref props, .. } = *state;
		doc.set_text(state.title, &(props.title)(cursor));
		let first = cursor.first_of_month();
		let [previous, next] = state.turns;
		let ends = [
			props.min.is_some_and(|min| min >= first),
			props.max.is_some_and(|max| max < first.add_months(1)),
		];
		for (button, label, end) in
			[(previous, &props.previous, ends[0]), (next, &props.next, ends[1])]
		{
			doc.patch_component::<Button>(button, Button::default().label(label).disabled(end));
		}
		for (i, &head) in (0..).zip(&state.weekdays) {
			doc.set_text(head, &(props.weekday)((props.week_start + i) % 7));
		}
		let start = props.start(cursor);
		for (i, &node) in (0..).zip(&state.days) {
			let day = start.add_days(i);
			let on = value == Some(day);
			doc.set_text(node, &day.day.to_string());
			doc.set_attr(node, "aria-label", (props.day_label)(day));
			doc.set_attr(node, "tabindex", if day == cursor { "0" } else { "-1" });
			doc.set_attr(node, "aria-selected", crate::aria(on));
			doc.set_attr(node, "data-state", if on { "checked" } else { "unchecked" });
			doc.set_attr(node, "data-today", props.today == Some(day));
			doc.set_attr(node, "data-outside", day.month != cursor.month);
			doc.set_attr(node, "aria-disabled", crate::aria(!props.takes(day)));
		}
		crate::set_label(doc, root, props.label.as_deref());
	}
}

/// ```html
/// <div>
///   <button part="trigger"><span part="value"></span></button>
///   <div part="popup" role="dialog"><!-- Calendar --></div>
/// </div>
/// ```
///
/// A button that opens a [`Calendar`] in a [`Popover`], with focus on the
/// chosen day. Choosing closes it. Children go in the button after the value.
/// The button has `data-placeholder` while nothing is chosen.
#[derive(Clone, Debug, Props)]
pub struct DatePicker {
	/// What it opens, and the value: [`Calendar::value`] controls it.
	#[prop(default = Calendar::default())]
	calendar:    Calendar,
	/// Shown while nothing is chosen.
	#[prop(into)]
	placeholder: String,
	/// Writes the chosen day in the button.
	#[prop(default = |date| date.to_string())]
	format:      fn(Date) -> String,
	/// Ignores clicks and leaves the Tab order.
	disabled:    bool,
	/// Accessible name.
	#[prop(into)]
	label:       Option<String>,
}

/// The user chose another day in a [`DatePicker`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatePickerChange {
	/// The date picker.
	pub target: NodeId,
	/// The day.
	pub value:  Date,
}

/// State of a mounted [`DatePicker`].
#[derive(Debug)]
pub struct DatePickerState {
	trigger:  NodeId,
	text:     NodeId,
	popup:    NodeId,
	calendar: NodeId,
	value:    Option<Date>,
	props:    DatePicker,
}

impl DatePicker {
	/// The day chosen in the date picker mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<Date> {
		doc.component_state::<Self>(root)?.value
	}
}

impl RetainedComponent for DatePicker {
	type Action = DatePickerChange;
	type Props<'a> = Self;
	type State = DatePickerState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-date-picker", &sheet!("../styles/picker.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, DatePickerState) {
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let trigger = doc.mount_component::<Button>(root, Button::default());
		doc.set_attr(trigger, "part", "trigger");
		let text = doc.create(Tag::Span);
		doc.set_attr(text, "part", "value");
		doc.append(trigger, text);
		let popup = doc.mount_component::<Popover>(root, Popover::default().trigger(trigger));
		doc.set_attr(popup, "part", "popup");
		let calendar = doc.mount_component::<Calendar>(popup, props.calendar.clone());
		doc.on_action::<PopoverChange>(popup, move |doc, change| {
			if change.open {
				Calendar::focus(doc, calendar);
			}
			true
		});
		doc.on_action::<CalendarChange>(popup, move |doc, change| {
			let value = change.value;
			Popover::set_open(doc, popup, false);
			let changed = doc.update_component::<Self, _>(root, |_, state| {
				let changed = state.value != Some(value);
				if state.props.calendar.value.is_none() {
					state.value = Some(value);
				}
				changed
			});
			if changed == Some(true) {
				doc.emit(root, DatePickerChange { target: root, value });
			}
			true
		});
		let value = props.calendar.value.or(props.calendar.default_value);
		(root, DatePickerState { trigger, text, popup, calendar, value, props })
	}

	fn slot(_: &Document, _: NodeId, state: &DatePickerState) -> NodeId {
		state.trigger
	}

	fn patch(doc: &mut Document, _: NodeId, state: &mut DatePickerState, props: Self) {
		state.value = props.calendar.value.or(state.value);
		doc.patch_component::<Calendar>(state.calendar, props.calendar.clone());
		if props.disabled {
			Popover::set_open(doc, state.popup, false);
		}
		state.props = props;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut DatePickerState) {
		let DatePickerState { trigger, text, popup, value, ref props, .. } = *state;
		doc.set_text(text, &value.map_or_else(|| props.placeholder.clone(), props.format));
		doc.set_attr(trigger, "data-placeholder", value.is_none());
		doc.patch_component::<Button>(trigger, Button::default().disabled(props.disabled));
		crate::set_label(doc, trigger, props.label.as_deref());
		crate::set_label(doc, popup, props.label.as_deref());
	}
}

#[cfg(test)]
mod tests {
	use super::Date;

	#[test]
	fn dates_count_through_leap_years_and_ends_of_months() {
		let date = |y, m, d| Date::new(y, m, d).expect("a day");
		assert_eq!(Date::new(2025, 2, 29), None);
		assert_eq!(Date::new(1900, 2, 29), None);
		assert_eq!(date(2000, 2, 29).add_days(1), date(2000, 3, 1));
		assert_eq!(date(1970, 1, 1).add_days(-1), date(1969, 12, 31));
		assert_eq!(date(2024, 1, 31).add_months(1), date(2024, 2, 29));
		assert_eq!(date(2024, 1, 31).add_months(-2), date(2023, 11, 30));
		assert_eq!(date(2026, 8, 12).weekday(), 2, "a Wednesday");
		let mut day = date(1999, 12, 31);
		for _ in 0..1500 {
			let next = day.add_days(1);
			assert!(next > day);
			assert_eq!(next.weekday(), (day.weekday() + 1) % 7);
			assert_eq!(next.add_days(-1), day);
			day = next;
		}
	}
}
