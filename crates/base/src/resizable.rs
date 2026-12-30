//! Panels with handles between them that share their room, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, PointerButton, Props, RetainedComponent, Sheet, Tag,
	sheet,
};

use crate::group::plain_key;

/// What an arrow key moves a handle by, in px.
const STEP: f32 = 16.0;

/// A panel of a [`Resizable`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizablePanel {
	/// Its share of the room, against the others'.
	pub size: f32,
	/// The least a handle leaves it, in px.
	pub min:  f32,
	/// The most a handle gives it, in px.
	pub max:  f32,
}

impl ResizablePanel {
	/// A panel with this share of the room.
	pub const fn new(size: f32) -> Self {
		Self { size, min: 0.0, max: f32::INFINITY }
	}

	/// Sets the least a handle leaves it, in px.
	#[must_use]
	pub const fn min(mut self, min: f32) -> Self {
		self.min = min;
		self
	}

	/// Sets the most a handle gives it, in px.
	#[must_use]
	pub const fn max(mut self, max: f32) -> Self {
		self.max = max;
		self
	}
}

/// ```html
/// <div>
///   <div part="panel"></div>
///   <div part="handle" role="separator" tabindex="0"></div>
///   <div part="panel"></div>
/// </div>
/// ```
///
/// Mount what a panel holds under [`Resizable::panel`]. A handle moves room
/// between the two panels beside it, by dragging, by the arrow keys, and with
/// Home and End as far as it goes. It has `data-dragging` meanwhile. The
/// panels keep their shares when the whole changes size.
///
/// A handle is 6 px wide unless the app's CSS says otherwise.
#[derive(Clone, Debug, Props)]
pub struct Resizable {
	/// The panels, in order. How many there are is fixed at mount.
	panels:   Vec<ResizablePanel>,
	/// Puts them one above the other. Fixed at mount.
	vertical: bool,
	/// Accessible name of the handles.
	#[prop(into, default = "Resize".to_owned())]
	label:    String,
}

/// The user moved a handle of a [`Resizable`].
#[derive(Clone, Debug, PartialEq)]
pub struct ResizableChange {
	/// The resizable.
	pub target: NodeId,
	/// The share of each panel, adding up to what they did: worth keeping for
	/// the next time.
	pub sizes:  Vec<f32>,
	/// The drag ended, or a key was pressed.
	pub done:   bool,
}

/// A drag under way.
#[derive(Clone, Copy, Debug)]
struct Drag {
	handle: usize,
	/// Where the pointer went down, in px.
	from:   f32,
	/// The sizes of the two panels then, in px.
	sizes:  (f32, f32),
}

/// State of a mounted [`Resizable`].
#[derive(Debug)]
pub struct ResizableState {
	panels:  Vec<NodeId>,
	handles: Vec<NodeId>,
	drag:    Option<Drag>,
	props:   Resizable,
}

impl Resizable {
	/// Panel `index` of the resizable mounted at `root`, for its content.
	pub fn panel(doc: &Document, root: NodeId, index: usize) -> Option<NodeId> {
		let state = doc.component_state::<Self>(root)?;
		state.panels.get(index).copied()
	}

	/// The share of each panel of the resizable mounted at `root`.
	pub fn sizes(doc: &Document, root: NodeId) -> Vec<f32> {
		doc.component_state::<Self>(root)
			.map_or_else(Vec::new, |state| state.props.panels.iter().map(|panel| panel.size).collect())
	}
}

impl ResizableState {
	/// The sizes of the panels beside `handle`, in px.
	fn beside(&self, doc: &Document, handle: usize) -> (f32, f32) {
		let size = |i: usize| {
			let rect = doc.rect_now(self.panels[i]).raw();
			if self.props.vertical { rect.h } else { rect.w }
		};
		(size(handle), size(handle + 1))
	}

	/// Moves `handle` by `by` px from where the panels had `sizes`; returns
	/// whether that changed anything.
	fn shift(&mut self, handle: usize, sizes: (f32, f32), by: f32) -> bool {
		let room = sizes.0 + sizes.1;
		if room <= 0.0 {
			return false;
		}
		let (a, b) = (self.props.panels[handle], self.props.panels[handle + 1]);
		let least = a.min.max(room - b.max);
		let most = a.max.min(room - b.min);
		// Without room for both limits, the handle stays.
		if least > most {
			return false;
		}
		let share = a.size + b.size;
		let first = (sizes.0 + by).clamp(least, most) / room * share;
		self.props.panels[handle].size = first;
		self.props.panels[handle + 1].size = share - first;
		(first - a.size).abs() > f32::EPSILON
	}
}

const fn along(vertical: bool, ev: &Event) -> f32 {
	if vertical { ev.y } else { ev.x }
}

fn report(doc: &mut Document, root: NodeId, done: bool) {
	let sizes = Resizable::sizes(doc, root);
	doc.emit(root, ResizableChange { target: root, sizes, done });
}

fn end(doc: &mut Document, root: NodeId) {
	let dragged = doc.update_component::<Resizable, _>(root, |_, state| state.drag.take());
	if let Some(Some(_)) = dragged {
		doc.release_pointer_capture();
		report(doc, root, true);
	}
}

fn key(doc: &mut Document, root: NodeId, handle: usize, ev: &mut Event) {
	let Some(state) = doc.component_state::<Resizable>(root) else {
		return;
	};
	let (back, on) = if state.props.vertical {
		(Key::Up, Key::Down)
	} else {
		(Key::Left, Key::Right)
	};
	let by = match plain_key(ev) {
		Some(key) if key == back => -STEP,
		Some(key) if key == on => STEP,
		Some(Key::Home) => f32::NEG_INFINITY,
		Some(Key::End) => f32::INFINITY,
		_ => return,
	};
	ev.prevent();
	ev.stop();
	let changed = doc.update_component::<Resizable, _>(root, |doc, state| {
		let sizes = state.beside(doc, handle);
		state.shift(handle, sizes, by)
	});
	if changed == Some(true) {
		report(doc, root, true);
	}
}

impl RetainedComponent for Resizable {
	type Action = ResizableChange;
	type Props<'a> = Self;
	type State = ResizableState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-resizable", &sheet!("../styles/resizable.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, ResizableState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(
			root,
			"data-orientation",
			if props.vertical {
				"vertical"
			} else {
				"horizontal"
			},
		);
		doc.append(parent, root);
		let (mut panels, mut handles) = (Vec::new(), Vec::new());
		for index in 0..props.panels.len() {
			if index > 0 {
				let handle = doc.create(Tag::Div);
				doc.set_attr(handle, "part", "handle");
				doc.set_attr(handle, "role", "separator");
				doc.set_attr(handle, "tabindex", "0");
				// A separator lies across the way it moves.
				let across = if props.vertical {
					"horizontal"
				} else {
					"vertical"
				};
				doc.set_attr(handle, "aria-orientation", across);
				doc.append(root, handle);
				handles.push(handle);
			}
			let panel = doc.create(Tag::Div);
			doc.set_attr(panel, "part", "panel");
			doc.append(root, panel);
			panels.push(panel);
		}
		for (index, &handle) in handles.iter().enumerate() {
			doc.on(handle, EventKind::PointerDown, move |doc, ev| {
				if ev.button != PointerButton::Primary {
					return;
				}
				ev.prevent();
				ev.stop();
				doc.focus(handle);
				doc.set_pointer_capture(handle);
				doc.update_component::<Self, _>(root, |doc, state| {
					let from = along(state.props.vertical, ev);
					let sizes = state.beside(doc, index);
					state.drag = Some(Drag { handle: index, from, sizes });
				});
			});
			doc.on(handle, EventKind::PointerMove, move |doc, ev| {
				let changed = doc.update_component::<Self, _>(root, |_, state| {
					let drag = state.drag?;
					let by = along(state.props.vertical, ev) - drag.from;
					Some(state.shift(drag.handle, drag.sizes, by))
				});
				if changed.flatten() == Some(true) {
					report(doc, root, false);
				}
			});
			for kind in [EventKind::PointerUp, EventKind::PointerCancel, EventKind::LostPointerCapture]
			{
				doc.on(handle, kind, move |doc, _| end(doc, root));
			}
			doc.on(handle, EventKind::KeyDown, move |doc, ev| key(doc, root, index, ev));
		}
		(root, ResizableState { panels, handles, drag: None, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut ResizableState, mut props: Self) {
		props.panels.truncate(state.panels.len());
		// Fewer than there are leaves the rest as they were.
		let kept = state.props.panels.iter().skip(props.panels.len()).copied();
		props.panels.extend(kept);
		props.vertical = state.props.vertical;
		state.props = props;
	}

	fn render(doc: &mut Document, _: NodeId, state: &mut ResizableState) {
		let panels = &state.props.panels;
		for (&node, panel) in state.panels.iter().zip(panels) {
			doc.set_style(node, format!("flex: {} 1 0px", panel.size));
		}
		for (index, &handle) in state.handles.iter().enumerate() {
			let share = panels[index].size + panels[index + 1].size;
			let part = if share > 0.0 {
				panels[index].size / share
			} else {
				0.0
			};
			doc.set_attr(handle, "aria-valuemin", "0");
			doc.set_attr(handle, "aria-valuemax", "100");
			doc.set_attr(handle, "aria-valuenow", (part * 100.0).round().to_string());
			let dragging = state.drag.is_some_and(|drag| drag.handle == index);
			doc.set_attr(handle, "data-dragging", dragging);
			crate::set_label(doc, handle, Some(&state.props.label));
		}
	}
}
