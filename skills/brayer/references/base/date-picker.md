# Date picker

> A calendar that opens from a button

```rust
use brayer::base::{Calendar, Date, DatePicker, DatePickerChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L827. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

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

pub fn date_picker(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Opens on the chosen day");
	let picker = doc.mount_component::<DatePicker>(
		stage,
		DatePicker::default()
			.calendar(demo_calendar())
			.placeholder("Pick a day"),
	);
	doc.add_class(picker, "b-date");
	IconHandle::mount(Icon::Chev, doc, doc.children(picker)[0]);
	let popup = doc.children(picker)[1];
	doc.add_class(popup, "b-surface");
	doc.add_class(doc.children(popup)[0], "b-calendar");
	let out = readout(doc, stage, "Nothing chosen yet");
	doc.on_action::<DatePickerChange>(picker, move |doc, change| {
		doc.set_text(out, &format!("Chose {}", change.value));
		true
	});
}
```
