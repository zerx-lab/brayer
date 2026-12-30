# Color

> The theme's color tokens

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/foundations.rs#L11. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn color(doc: &mut Document, page: NodeId) {
	let families: [(&str, &[&str]); 5] = [
		("Surfaces", &["bg-1", "bg-2", "bg-3", "bg-4", "bg-5", "bg-6"]),
		("Text", &["t1", "t2", "t3", "t4"]),
		("Fills and lines", &["fill-1", "fill-2", "fill-3", "fill-4", "l1", "l2", "l3", "l4"]),
		("Meaning", &["accent", "ok", "warn", "bad", "live"]),
		("Data", &["data-0", "data-1", "data-2", "data-3", "data-4", "data-5", "data-6", "data-7"]),
	];
	for (title, tokens) in families {
		let stage = demo(doc, page, title);
		for token in tokens {
			let swatch = element(doc, stage, Tag::Div, "swatch");
			ui!(retain doc, swatch => <i style={format!("background:var(--{token})")}/>);
			ui!(retain doc, swatch => <code>{format!("--{token}")}</code>);
		}
	}
}
```
