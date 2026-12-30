//! Source code edited by the user: the framework's painted code view as one
//! component.

use std::{
	cell::{Cell, RefCell},
	rc::Rc,
};

use stencil_code::{
	CodeAction, CodeHandle, CodePolicy, Diagnostic, FileMeta, Kind, Layout, WhitespaceMode,
	WrapMode, find::Mode,
};
use stencil_textbuf::{
	Rope,
	encoding::{self, Indent},
};
use stencil_ui::{
	Document, EditContext, EventKind, Key, NodeId, Plugin, Props, RetainedComponent, Sheet, Tag,
	sheet,
};

/// ```html
/// <div>
///   <div part="editor" role="textbox" aria-multiline="true"></div>
/// </div>
/// ```
///
/// Highlighting, line numbers, folding, several carets, undo, find and
/// replace. The app gives it a height.
///
/// Its text is painted, so its colors are properties the app sets on it:
/// `--ed-*` for the view (`--ed-fg`, `--ed-num`, `--ed-sel`, `--ed-caret`) and
/// `--tk-*` for the tokens. `--code-font` is its font.
///
/// The find bar has no look either: give `.find-bar` a background, since it
/// floats over the text. Its parts are `.find-search` (the field),
/// `.find-count`, `.find-toggle` and `.find-button`. The field's frame and the
/// scrollbar take their colors from the kit's tokens.
///
/// Tab indents. To leave by keyboard, press Escape first, then Tab; a
/// read-only editor lets Tab pass.
#[derive(Clone, Debug, Props)]
pub struct Editor {
	/// Sets the text. One that differs from what is shown replaces it after a
	/// patch, and undo starts over.
	#[prop(into)]
	value:         Option<String>,
	/// The first text.
	#[prop(into)]
	default_value: String,
	/// The language by name or file extension (`rust`, `ts`); without one the
	/// text stays plain. Undo starts over when it changes.
	#[prop(into)]
	language:      Option<String>,
	/// Shows the text, to select and to copy.
	read_only:     bool,
	/// Numbers the lines.
	#[prop(default = true)]
	line_numbers:  bool,
	/// Breaks long lines. The user can switch it too.
	wrap:          bool,
	/// Draws every space and tab, not only the selected ones.
	whitespace:    bool,
	/// Columns of one level of indentation.
	#[prop(default = 4)]
	tab_size:      u8,
	/// Indents with tabs instead of spaces.
	hard_tabs:     bool,
	/// Text size in pixels, from 8 to 32. The user can change it too.
	#[prop(default = 13)]
	font_size:     u16,
	/// Accessible name.
	#[prop(into)]
	label:         Option<String>,
}

/// The user edited the text of an [`Editor`]. [`Editor::value_of`] reads it:
/// a long text is not copied on every key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorChange {
	/// The editor.
	pub target: NodeId,
}

/// Where Tab goes.
#[derive(Debug, Default)]
struct TabKey {
	read_only: Cell<bool>,
	/// Escape was the last key.
	escaped:   Cell<bool>,
}

impl TabKey {
	fn edits(&self, doc: &mut Document, editor: NodeId, multiline: bool) {
		let read_only = self.read_only.get();
		doc.set_edit_context(editor, Some(EditContext { multiline, read_only }));
	}
}

/// State of a mounted [`Editor`].
pub struct EditorState {
	code:      CodeHandle,
	source:    Rc<RefCell<stencil_code::Document>>,
	tab:       Rc<TabKey>,
	wrap:      bool,
	font_size: u16,
	props:     Editor,
}

impl Editor {
	/// The text of the editor mounted at `root`.
	pub fn value_of(doc: &Document, root: NodeId) -> Option<String> {
		let state = doc.component_state::<Self>(root)?;
		Some(state.source.borrow().text.to_string())
	}

	/// The code view of the editor mounted at `root`, for what has no prop:
	/// carets, commands, a minimap, inlay hints. See [`crate::code`].
	pub fn code(doc: &Document, root: NodeId) -> Option<CodeHandle> {
		doc.component_state::<Self>(root).map(|state| state.code)
	}

	/// Moves focus into the text.
	pub fn focus(doc: &mut Document, root: NodeId) {
		if let Some(code) = Self::code(doc, root) {
			code.focus(doc);
		}
	}

	/// Opens the find bar, with a field to replace by if `replace`.
	pub fn open_find(doc: &mut Document, root: NodeId, replace: bool) {
		if let Some(code) = Self::code(doc, root) {
			code.with(doc, |doc, view, source| view.open_find(doc, source, Mode::Find, replace));
		}
	}

	/// Marks ranges of the text (in bytes) as wrong, in place of those marked
	/// before. They move with the edits that follow.
	pub fn set_diagnostics(doc: &mut Document, root: NodeId, list: Vec<Diagnostic>) {
		if let Some(code) = Self::code(doc, root) {
			code.with(doc, |doc, view, source| view.set_diagnostics(doc, source, list));
		}
	}

	fn indent(&self) -> Indent {
		if self.hard_tabs {
			Indent::Tabs
		} else {
			Indent::Spaces(self.tab_size)
		}
	}

	fn source(&self, doc: &Document, text: Rope) -> stencil_code::Document {
		let size = u64::try_from(text.len()).unwrap_or(u64::MAX);
		let mut meta = FileMeta::new("", Kind::Code, size, encoding::Meta::default(), false);
		meta.language.clone_from(&self.language);
		stencil_code::Document::new(text, meta, &doc.work_wake())
	}
}

/// Unlike the other sheets here it is in no layer: it answers the code view's,
/// which is in none.
const FIND: Sheet = sheet!("../styles/find.css");

/// Marks a document that has the code view's sheets.
struct Styled;

/// Adds what the code view needs once per document.
fn install(doc: &mut Document) {
	let body = doc.body();
	if doc.state::<Styled>(body).is_some() {
		return;
	}
	doc.set_state(body, Styled);
	stencil_highlight::Highlight::register();
	// Registers the kit's properties too, which the code view's sheet uses.
	stencil_kit::add_sheets(doc, &[stencil_highlight::SHEET, stencil_code::SHEET, FIND]);
}

impl RetainedComponent for Editor {
	type Action = CodeAction;
	type Props<'a> = Self;
	type State = EditorState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-editor", &sheet!("../styles/editor.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, EditorState) {
		install(doc);
		let root = doc.create(Tag::Div);
		doc.append(parent, root);
		let text = Rope::from(
			props
				.value
				.as_ref()
				.unwrap_or(&props.default_value)
				.as_str(),
		);
		let source = Rc::new(RefCell::new(props.source(doc, text)));
		let code = CodeHandle::mount(doc, root, source.clone(), Layout::Block);
		doc.set_attr(code.root(), "part", "editor");

		let tab = Rc::new(TabKey::default());
		let editor = code.root();
		let keys = tab.clone();
		doc.on_capture(root, EventKind::KeyDown, move |doc, ev| match ev.key {
			Some(Key::Escape) => keys.escaped.set(true),
			Some(Key::Tab) => {
				if keys.escaped.get() {
					// Text of several lines takes Tab as text; of one, it moves
					// focus.
					keys.edits(doc, editor, false);
				}
			},
			_ => {
				if keys.escaped.replace(false) {
					keys.edits(doc, editor, true);
				}
			},
		});
		let keys = tab.clone();
		doc.on(editor, EventKind::Blur, move |doc, _| {
			if keys.escaped.replace(false) {
				keys.edits(doc, editor, true);
			}
		});
		let keys = tab.clone();
		doc.provide(root, CodePolicy {
			keeps: Some(Rc::new(move |_, _, press| {
				press.key == Key::Tab && (keys.read_only.get() || keys.escaped.get())
			})),
			..CodePolicy::default()
		});

		// The view needs a turn on every frame, which its waker asks for.
		doc.after_work_for(root, move |doc| {
			let (now, window) = (doc.now, doc.window_focused());
			if code.tick(doc, now, window) {
				doc.wake_at(now);
			}
			false
		});
		let (wrap, font_size) = (props.wrap, props.font_size);
		(root, EditorState { code, source, tab, wrap, font_size, props })
	}

	fn patch(doc: &mut Document, _: NodeId, state: &mut EditorState, props: Self) {
		let other_language = props.language != state.props.language;
		let text = {
			let source = state.source.borrow();
			match &props.value {
				Some(value) if source.text != value.as_str() => Some(Rope::from(value.as_str())),
				_ => other_language.then(|| source.text.clone()),
			}
		};
		if let Some(text) = text {
			let mut source = state.source.borrow_mut();
			if other_language {
				// Views follow a document by its version.
				let version = source.version;
				*source = props.source(doc, Rope::new());
				source.version = version;
			}
			source.reset(text);
		}
		if props.wrap != state.props.wrap {
			state.wrap = props.wrap;
		}
		if props.font_size != state.props.font_size {
			state.font_size = props.font_size;
		}
		state.props = props;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut EditorState) {
		let EditorState { code, tab, wrap, font_size, props, .. } = state;
		let (editor, read_only) = (code.root(), props.read_only);
		tab.read_only.set(read_only);
		tab.edits(doc, editor, true);
		doc.set_attr(editor, "aria-readonly", crate::aria(read_only));
		doc.set_attr(editor, "aria-label", props.label.clone().unwrap_or_else(|| "Editor".into()));
		code.with(doc, |doc, view, source| {
			source.meta.read_only = read_only.then(|| "Read-only".to_owned());
			source.meta.indent = props.indent();
			source.meta.tab_width = props.tab_size;
			view.set_line_numbers(doc, props.line_numbers);
			view.set_font(doc, *font_size);
			view.set_whitespace(
				doc,
				if props.whitespace {
					WhitespaceMode::All
				} else {
					WhitespaceMode::Selection
				},
			);
			view.set_tab_width(doc, source, u32::from(props.tab_size));
			view.set_wrap(
				doc,
				source,
				if *wrap {
					WrapMode::Word
				} else {
					WrapMode::Never
				},
			);
		});
		let now = doc.now;
		doc.wake_at(now);
	}

	/// What it does not handle goes on to the app, through [`crate::code`].
	fn action(
		doc: &mut Document,
		root: NodeId,
		state: &mut EditorState,
		action: &CodeAction,
	) -> bool {
		match action {
			CodeAction::Edited(_) => {
				doc.emit(root, EditorChange { target: root });
				false
			},
			CodeAction::ToggleWrap => {
				state.wrap = !state.wrap;
				true
			},
			CodeAction::FontSize(size) => {
				state.font_size = *size;
				true
			},
			_ => false,
		}
	}
}
