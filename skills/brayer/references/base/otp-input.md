# Code input

> A code of a few digits

```rust
use brayer::base::{OtpInput, OtpInputChange};
```

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/base.rs#L482. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn otp_input(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Takes digits, typed or pasted");
	let code = doc.mount_component::<OtpInput>(stage, OtpInput::default().label("Code"));
	doc.add_class(code, "b-code");
	let out = readout(doc, stage, "Six digits");
	doc.on_action::<OtpInputChange>(code, move |doc, change| {
		doc.set_text(
			out,
			if change.complete {
				"Complete"
			} else {
				"Six digits"
			},
		);
		true
	});
}
```
