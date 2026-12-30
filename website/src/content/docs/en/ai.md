---
title: Coding with AI
description: Rules for Claude Code, Codex, Cursor and other coding agents that write Brayer apps, and the documentation in a form they can read.
order: 7
---

Coding agents know little about Brayer and fill the gaps with habits from the browser or from other Rust frameworks. The Brayer skill gives them the rules on this page, all guides, the code of every component and the list of supported CSS. It is a folder in your project, so agents read it without opening this website.

## Install the skill

You need Node.js. Run this in your project's root and choose your agents:

```sh
npx skills add zerx-lab/brayer --skill brayer
```

Commit the files it adds, including `skills-lock.json`, so that everyone on the project has the same version.

## Update the skill

Every Brayer release comes with its own skill. This installs the newest one:

```sh
npx skills update brayer
```

The skill should describe the version your project uses. If you stay on an older Brayer, install the skill of that `tag`, here `v0.2.0`. `update` then leaves it alone. To go back to the newest one, run the install command above again.

```sh
npx skills add zerx-lab/brayer@v0.2.0 --skill brayer
```

`skills` does not update on its own. The skill does tell agents to compare its version with the `tag` in `Cargo.toml` and to install the matching one when they differ. So after you change the `tag`, the next agent that works on the project brings the skill along.

## Without the skill

Agents that can open web pages can read the same content here:

| Address | Content |
| --- | --- |
| [`/llms.txt`](https://brayer.pages.dev/llms.txt) | An index of every guide and component |
| [`/llms-full.txt`](https://brayer.pages.dev/llms-full.txt) | All of it in one file |
| [`/css.md`](https://brayer.pages.dev/css.md) | The CSS the framework supports, and what it rejects |
| `/docs/testing.md`, `/components/button.md` | Any guide or component page as Markdown: its address with `.md` at the end |

## General rules

- **Match the version.** These rules describe one version of Brayer. If the `tag` in `Cargo.toml` is a different one, install the skill of that version with `npx skills add zerx-lab/brayer@<tag> --skill brayer -y`, read it again and tell the user. If that version has no skill, work from its source.
- **Look it up, don't guess.** Before using a component, read its page: the code there compiles and runs. For anything else, read the source Cargo has downloaded. `cargo metadata --format-version 1` gives its location as the `manifest_path` of `brayer` and of `stencil-ui`.
- **Depend on `brayer` alone.** Never add a `stencil-*` crate: a second copy of the framework has types that do not match. Everything is under `brayer::ui`, `brayer::kit`, `brayer::base`, `brayer::theme`, `brayer::icons`, `brayer::window` and `brayer::harness`. Don't edit files under `~/.cargo`.
- **This is not a web page.** There is no JavaScript, no npm package, no HTML string and no web view. `ui!` looks like JSX but creates its elements once: there are no hooks, no signals and no re-rendering.
- **Let builds finish.** The first build takes minutes. `Blocking waiting for file lock` means that another build is running: wait for it and don't kill Cargo. Work in the debug profile.
- **Fix the cause.** Don't change the interface, loosen an assertion or add a retry just to make a test pass.
- **Justify `unsafe`.** Every `unsafe` block has a `// SAFETY:` comment that says why it is sound.
- **Check your work.** Run `cargo test`. After a visible change, also run `cargo run -- shot --theme both` and look at the pictures in `target/shots`. Don't capture the desktop or drive the window with system automation. Report only checks you ran.

## Rules for interface code

- Create the structure once with `ui!(retain doc, parent => …)` and keep the ids you need with `ref`. Then change those elements with `doc.set_text`, `doc.add_class` and `doc.set_attr`. Don't rebuild a subtree to change a text.
- Give every `for` in `ui!` a `key` from the data, such as a file's id, not its position in the list.
- Use a component before you write one. `brayer::kit` has finished components. `brayer::base` has the behavior without a look, for a design of your own. A `div` with a click handler is not a button: it lacks focus, keyboard and accessibility.
- Style `brayer::base` components by the attributes they set, such as `[part='thumb']` and `[data-state='open']`. Don't invent class names for their parts.
- Handlers run on the UI thread, so keep them short. Slow work goes elsewhere, stores its result and calls `wake.wake()`. The app gets that `brayer::window::Wake` in its `waker` method and applies results to the document in `refresh`. The gallery's [`lib.rs`](https://github.com/zerx-lab/brayer/blob/release/examples/gallery/src/lib.rs) does this with fonts.
- For delays, use `doc.after_for(node, ms, …)`, which ends with its element. Read the time from `doc.now`. Never sleep or read the system clock for an animation or a timer: tests move the app's own clock.
- Name every control that shows only an icon: `.label(…)` on an `IconButton`, `aria-label` on an element. Only these need a tooltip, which is their `title` and requires the `kit::chrome::Chrome` extension.
- Keep `kit::install` in `boot` and `Theme::follow` in `preferences`. Without them, components have no styles or don't follow the system's theme.

## Rules for CSS

Put styles in a `.css` file and load it with `sheet!`. It checks the file while compiling, so a property the framework does not support fails the build. The framework supports a large part of CSS, not all of it. Check the [list of supported CSS](https://brayer.pages.dev/css.md) before you use something unusual. These are the usual mistakes:

| Not supported | Write instead |
| --- | --- |
| `@media (min-width: 600px)`, `@media (width < 600px)` | The wide layout first, then `@media (max-width: 599px)` |
| `@supports (display: grid)` | Nothing: every platform supports the same CSS |
| `aspect-ratio: 16 / 9` | A width and a height |
| `grid-template-areas: "a b"` | `grid-column: 1 / 3` on the children |
| `height: 100dvh` | `height: 100vh` |
| `width: fit-content` | `width: max-content` |
| `font-feature-settings: "tnum"` | `font-variant-numeric: tabular-nums` |
| `-webkit-text-fill-color: transparent` | `color: transparent` |
| `counter-reset: item` | Numbers set from Rust with `doc.set_text` |
| `color: lab(50% 40 60)` | `color: oklch(60% 0.1 250)` |

- `@font-face` is ignored without an error. Register fonts from Rust.
- Take colors from the [theme's variables](../styling/#colors-that-follow-the-theme). Write a color of your own as `light-dark(…, …)`, not as a second rule under `[data-theme='dark']`.
- Never move text or icons by a pixel or two to center them, whether with `top`, `margin`, `translate` or `vertical-align`. Trim the text's box instead:

```css
.status {
	display: flex;
	align-items: center;
	gap: 6px;

	.label { text-box: trim-both cap alphabetic; }
}
```

- A rule that sets `display` on an element you hide with `hidden` needs `:not([hidden])`, or the element stays visible.
- Put `:has()` on an element with a class of its own and few descendants, not on a container of the whole window: every change inside is checked against it.

## Design defaults

These apply unless the project has design rules of its own.

- Use the sans font for everything people read, and the monospace font only for code and terminal output. Numbers that change or line up in a column get `font-variant-numeric: tabular-nums`.
- Write labels in sentence case, not in capitals.
- Color carries meaning. Use `--accent` for the primary action, focus and switches that are on, with one primary action per view. A selected row gets a neutral background such as `--fill-3`. Text has a contrast of at least 4.5:1 in both themes.
- Use one surface per group, divided inside by `1px` lines in `--l1`. Don't put cards inside cards.
- Leave out decoration: colored stripes on the side of rounded boxes, glows, gradient buttons, pill-shaped text buttons and slate-blue dark themes.
- Use `glass()` and blur only on things that float, such as menus and dialogs, never behind text people read or edit.
- Design the loading, empty and error states along with the normal one. An empty view says what to do next, an error says what failed and offers a way on.
- Prefer undo to a question. Where something is lost for good, ask with a `Dialog::new(…)` that is `.alert()` and `.danger(true)`, name the result on the button ("Delete branch", not "OK") and never make it the default.
- Keep motion short, and animate `opacity` and `transform`, not sizes in a long list. Typing and moving through a list with the keyboard have no animation.
- Every action works from the keyboard. Escape closes only the topmost layer. Nothing essential appears only on hover, because touch screens have none.
- State each fact once. Don't repeat a title, an icon or a status in neighboring elements.
- Look at the result in light and dark, and at a phone's size with `size 390 844`.

## Rules for tests

- Put each state worth looking at in a [script under `goldens/`](../testing/#screenshots), not in code that exists only for a screenshot.
- Use `wait 300` in scripts. It moves the app's clock and does not really wait.
- In `cargo test`, drive the app with `Session` and assert on what a user would notice: texts, states, what a click changes. Don't assert on style constants or on markup nobody sees.
- A test that fails now and then has a bug. Find it, don't run the test again.
