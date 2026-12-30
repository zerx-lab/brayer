---
title: CSS and themes
description: Style native Rust apps with real CSS. Which properties, selectors and at-rules Brayer supports, what it leaves out, and how light and dark themes work.
order: 4
---

Brayer reads standard CSS and lays it out itself, without a browser. Put your rules in a `.css` file and add it to the document:

```rust
doc.add_style(sheet!("app.css"));
```

`sheet!` compiles the file into the app, so there is nothing to ship beside it.

## Change styles without recompiling

During development, an open window can read your edited CSS directly. Compile the app, then open its window with `--control`:

```sh
cargo build
./target/debug/my-app --control /tmp/my-app.sock
```

After saving a CSS file, run this in the project's folder from another terminal:

```sh
./target/debug/my-app ctl css reload
```

The window takes on the new styles at once and the app keeps its state. `my-app` is the project from Getting started; use your app's name. The commands run the compiled program directly, because `cargo run` would recompile after a change to the CSS.

On Windows, use a port instead: add `--control 7420`, or any free port, to both commands, as in `my-app ctl --control 7420 css reload`.

## What is supported

| Area | Supported |
| --- | --- |
| Layout | Block, inline, flexbox, grid, tables, floats, `position` with `sticky` and `fixed` |
| Values | `calc()`, `min()`, `max()`, `clamp()`, custom properties with fallbacks |
| Colors | Hex, `rgb()`, `hsl()`, `oklab()`, `oklch()`, relative colors, `color-mix()`, `light-dark()` |
| Effects | Shadows, gradients, filters, `backdrop-filter`, blend modes, `clip-path`, masks, 3D transforms |
| Motion | Transitions, keyframes, scroll-driven animations, `spring()` easing |
| Selectors | Nesting, attributes, `:has()`, `:is()`, `:not()`, `:nth-child()`, `:focus-visible` |
| At-rules | `@media`, `@container`, `@layer`, `@scope`, `@keyframes`, `@starting-style` |

## What is different

- `@media` takes `max-width` and `max-height` in px, not `min-width` or ranges like `width < 600px`. Write the wide layout first and narrow it down.
- `aspect-ratio`, `grid-template-areas`, `@supports`, `@import` and `@property` are not supported.
- `@font-face` is ignored. Register fonts from Rust.
- On the web an app cannot draw with the fonts installed on the computer, and the built-in ones have no Chinese, Japanese, Korean or Arabic. Register a font for such text, or it shows as boxes. The gallery fetches one when it is first needed: see [`fonts.rs`](https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/fonts.rs).
- `dvh`, `svh` and `lvh` do not exist. A window has no address bar, so use `vh`.

An unknown property or a bad value drops only that declaration, and the error names its line and column. The rest of the sheet applies.

## Colors that follow the theme

`kit::install(&mut doc, &[&theme::GEIST])` defines the variables the components use. Use them in your own rules too, and your interface switches together with the components:

| Variables | Use |
| --- | --- |
| `--bg-1` to `--bg-6` | Surfaces, from a sunken field to the face of a popover |
| `--fill-1` to `--fill-4` | Translucent backgrounds: resting, hovered, pressed |
| `--l1` to `--l4` | Borders and dividers |
| `--t1` to `--t4` | Text, from strongest to faintest |
| `--accent` | The accent color |

```css
.card {
	border: 1px solid var(--l1);
	background: var(--bg-4);
	color: var(--t1);

	&:hover { background: var(--bg-5); }
	p { color: var(--t2); }
}
```

The [Color page](../../components/color/) shows all of them.

## Light and dark

The theme is an attribute on the root element, `data-theme`. To follow the system, call `Theme::follow` when the preferences change:

```rust
fn preferences(&mut self, system: Preferences) -> Preferences {
	Theme::follow(&mut self.doc, system)
}
```

To set it yourself, for example from a menu:

```rust
Theme::Dark.apply(doc);
```

For a color of your own, name both sides with `light-dark()`:

```css
.up { color: light-dark(#0a7a45, #4cc38a); }
```

## Next

Check how it looks and behaves [without opening a window](../testing/).
