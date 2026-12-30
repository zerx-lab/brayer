# Typography

> Text styles and font families

Code from the gallery, a Brayer app: https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/pages/foundations.rs#L29. `demo`, `element` and `readout` are its own helpers that lay out the page, not part of Brayer.

```rust
pub fn typography(doc: &mut Document, page: NodeId) {
	let stage = demo(doc, page, "Headings and text");
	ui!(retain doc, stage =>
		<div class="type">
			<h1>"Heading one"</h1>
			<h2>"Heading two"</h2>
			<h3>"Heading three"</h3>
			<p>
				"Body text with "<strong>"strong"</strong>", "<em>"emphasized"</em>", "
				<mark>"marked"</mark>", "<del>"deleted"</del>" and "<code>"inline code"</code>"."
			</p>
			<blockquote>"A quotation stands apart from the text around it."</blockquote>
		</div>
	);
	let stage = demo(doc, page, "Families");
	ui!(retain doc, stage =>
		<div class="type">
			<p style="font:20px var(--sans)">"Geist: the quick brown fox, 0123456789"</p>
			<p style="font:20px var(--mono)">"Ioskeley Mono: the quick brown fox, 0123456789"</p>
			<p style="font:22px var(--hand)">"Excalifont: the quick brown fox, 0123456789"</p>
		</div>
	);
	let stage = demo(doc, page, "Scripts");
	ui!(retain doc, stage =>
		<div class="type">
			<p>"简体中文：用 DOM 和 CSS 写界面"</p>
			<p>"日本語、한국어、Ελληνικά、Русский"</p>
			<p dir="rtl">"العربية من اليمين إلى اليسار"</p>
		</div>
	);
}
```
