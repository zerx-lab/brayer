# Calendar

> A day of a month

```rust
use brayer::base::{Calendar, CalendarChange, Date};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L807. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
/// The day the demos take for today: pictures of them must not change.
const TODAY: Option<Date> = Date::new(2026, 8, 12);

fn demo_calendar() -> Calendar {
	let calendar = Calendar::default().label("Day");
	match TODAY {
		Some(today) => calendar.today(today),
		None => calendar,
	}
}

pub fn calendar(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Any day");
	let any = doc.mount_component::<Calendar>(stage, demo_calendar());
	doc.add_class(any, "b-calendar");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<CalendarChange>(any, move |doc, change| {
		doc.set_text(out, &change.value.to_string());
		true
	});

	let stage = demo(doc, page, "No weekends, weeks from Sunday");
	let work = doc.mount_component::<Calendar>(
		stage,
		demo_calendar()
			.week_start(6)
			.blocked(|day| day.weekday() >= 5),
	);
	doc.add_class(work, "b-calendar");
}
```
