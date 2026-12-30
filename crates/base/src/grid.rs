//! Items on a grid the user drags and resizes into place, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, PointerButton, Props, RetainedComponent, Sheet, Tag,
	sheet,
};

use crate::group::plain_key;

/// The place of one item of a [`GridLayout`], in cells from 0: what an app
/// keeps for the next time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridArea {
	/// Identifies the item in the layout.
	pub id:       String,
	/// Its first column.
	pub col:      usize,
	/// Its first row.
	pub row:      usize,
	/// How many columns it takes.
	pub col_span: usize,
	/// How many rows it takes.
	pub row_span: usize,
	/// The least columns and rows the user can give it.
	pub min_span: (usize, usize),
	/// Stays where it is; the others flow around it.
	pub locked:   bool,
}

impl GridArea {
	/// An item of `col_span` by `row_span` cells at a column and a row.
	pub fn new(
		id: impl Into<String>,
		(col, row): (usize, usize),
		(col_span, row_span): (usize, usize),
	) -> Self {
		Self { id: id.into(), col, row, col_span, row_span, min_span: (1, 1), locked: false }
	}

	/// Sets the least columns and rows the user can give it.
	#[must_use]
	pub const fn min_span(mut self, cols: usize, rows: usize) -> Self {
		self.min_span = (cols, rows);
		self
	}

	/// Keeps it where it is.
	#[must_use]
	pub const fn locked(mut self) -> Self {
		self.locked = true;
		self
	}

	const fn overlaps(&self, other: &Self) -> bool {
		self.col < other.col + other.col_span
			&& other.col < self.col + self.col_span
			&& self.row < other.row + other.row_span
			&& other.row < self.row + self.row_span
	}
}

/// Fits `areas` to `columns`, pushes apart those that overlap and lets them
/// float up. `first` wins its row over the others.
fn settle(areas: &mut [GridArea], columns: usize, first: Option<usize>) {
	for area in &mut *areas {
		area.col_span = area.col_span.clamp(1, columns);
		area.row_span = area.row_span.max(1);
		area.col = area.col.min(columns - area.col_span);
	}
	let (mut placed, mut rest): (Vec<_>, Vec<_>) = (0..areas.len()).partition(|&i| areas[i].locked);
	rest.sort_by_key(|&i| (areas[i].row, first != Some(i), areas[i].col));
	for i in rest {
		let mut area = areas[i].clone();
		let free = |area: &GridArea| !placed.iter().any(|&other| area.overlaps(&areas[other]));
		if free(&area) {
			while area.row > 0 {
				area.row -= 1;
				if !free(&area) {
					area.row += 1;
					break;
				}
			}
		} else {
			while !free(&area) {
				area.row += 1;
			}
		}
		areas[i] = area;
		placed.push(i);
	}
}

/// ```html
/// <div role="group">
///   <div part="item" role="group" tabindex="0">
///     <div part="content"></div>
///     <div part="resize"></div>
///   </div>
///   <div part="placeholder"></div>
/// </div>
/// ```
///
/// Mount what an item holds under [`GridLayout::content`]. A press on an item,
/// but not on a control in it, drags it; one on its `resize` corner resizes
/// it. The others make room at once, and the placeholder shows where it will
/// land. The item has `data-dragging` meanwhile, `data-locked` when it is
/// locked. Give the others a transition of `left`, `top`, `width` and `height`
/// to have them glide.
///
/// Each item is a Tab stop: the arrow keys move it, with Shift they resize it,
/// Escape gives up a drag.
#[derive(Clone, Debug, Props)]
pub struct GridLayout {
	/// The first places. Other ones given later replace what the user made.
	areas:      Vec<GridArea>,
	/// How many columns share the width.
	#[prop(default = 12)]
	columns:    usize,
	/// The height of a row, in px.
	#[prop(default = 40.0)]
	row_height: f32,
	/// Space between items, in px.
	#[prop(default = 8.0)]
	gap:        f32,
	/// Accessible name.
	#[prop(into, default = "Grid layout".to_owned())]
	label:      String,
}

/// The user moved or resized an item of a [`GridLayout`], and let it go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridLayoutChange {
	/// The layout.
	pub target: NodeId,
	/// The place of every item.
	pub areas:  Vec<GridArea>,
}

#[derive(Clone, Copy, Debug)]
struct Parts {
	item:    NodeId,
	content: NodeId,
	resize:  NodeId,
}

/// A drag under way.
#[derive(Debug)]
struct Drag {
	index:  usize,
	resize: bool,
	/// Where the pointer went down, and how far it is from there, in px.
	from:   (f32, f32),
	by:     (f32, f32),
	/// The places then.
	areas:  Vec<GridArea>,
}

/// State of a mounted [`GridLayout`].
#[derive(Debug)]
pub struct GridLayoutState {
	/// The elements of `areas`, by index.
	items:       Vec<Parts>,
	areas:       Vec<GridArea>,
	placeholder: NodeId,
	drag:        Option<Drag>,
	props:       GridLayout,
}

impl GridLayout {
	/// The element for what item `id` of the layout mounted at `root` holds.
	pub fn content(doc: &Document, root: NodeId, id: &str) -> Option<NodeId> {
		let state = doc.component_state::<Self>(root)?;
		let index = state.areas.iter().position(|area| area.id == id)?;
		Some(state.items[index].content)
	}

	/// The place of every item of the layout mounted at `root`.
	pub fn areas_of(doc: &Document, root: NodeId) -> &[GridArea] {
		doc.component_state::<Self>(root)
			.map_or(&[], |state| &state.areas)
	}
}

impl GridLayoutState {
	/// Takes over `props.areas`, keeping the elements of the items that stay.
	fn sync(&mut self, doc: &mut Document, root: NodeId) {
		let old: Vec<_> = self.areas.drain(..).zip(self.items.drain(..)).collect();
		self.drag = None;
		self.areas.clone_from(&self.props.areas);
		settle(&mut self.areas, self.props.columns.max(1), None);
		for area in &self.areas {
			let known = old.iter().find(|(before, _)| before.id == area.id);
			let parts = known.map_or_else(|| item(doc, root), |&(_, parts)| parts);
			self.items.push(parts);
		}
		for (_, parts) in old {
			if !self.items.iter().any(|kept| kept.item == parts.item) {
				doc.remove(parts.item);
			}
		}
	}

	/// The width of a column and the height of a row, with their gaps.
	fn cell(&self, doc: &Document, root: NodeId) -> (f32, f32) {
		let GridLayout { columns, row_height, gap, .. } = self.props;
		let width = doc.rect_now(root).raw().w;
		(((width + gap) / columns.max(1) as f32).max(1.0), (row_height + gap).max(1.0))
	}

	/// Follows the drag: the item under the pointer goes to the nearest cell.
	fn follow(&mut self, doc: &Document, root: NodeId) {
		let (w, h) = self.cell(doc, root);
		let columns = self.props.columns.max(1);
		let Some(Drag { index, resize, by, ref areas, .. }) = self.drag else {
			return;
		};
		let near = |cells: usize, by: f32, size: f32| (cells as f32 + by / size).round().max(0.0);
		let mut next = areas.clone();
		let area = &mut next[index];
		if resize {
			let (cols, rows) = area.min_span;
			let most = columns - area.col;
			area.col_span = (near(area.col_span, by.0, w) as usize).clamp(cols.min(most), most);
			area.row_span = (near(area.row_span, by.1, h) as usize).max(rows);
		} else {
			area.col = near(area.col, by.0, w) as usize;
			area.row = near(area.row, by.1, h) as usize;
		}
		settle(&mut next, columns, Some(index));
		self.areas = next;
	}

	/// Moves or resizes item `index` a cell that way; returns whether the
	/// layout is another.
	fn nudge(&mut self, index: usize, key: Key, resize: bool) -> bool {
		let columns = self.props.columns.max(1);
		let bottom = bottom(&self.areas);
		// A row down may float back up: it goes on past what is in the way.
		for far in 1..=bottom.max(1) {
			let mut next = self.areas.clone();
			let area = &mut next[index];
			let (cols, rows) = area.min_span;
			match (key, resize) {
				(Key::Left, false) => area.col = area.col.saturating_sub(1),
				(Key::Right, false) => area.col += 1,
				(Key::Up, false) => area.row = area.row.saturating_sub(far),
				(Key::Down, false) => area.row += far,
				(Key::Left, true) => area.col_span = (area.col_span - 1).max(cols),
				(Key::Right, true) => {
					area.col_span = (area.col_span + 1).min(columns - area.col);
				},
				(Key::Up, true) => area.row_span = (area.row_span - 1).max(rows),
				(Key::Down, true) => area.row_span += 1,
				_ => return false,
			}
			settle(&mut next, columns, Some(index));
			if next != self.areas {
				self.areas = next;
				return true;
			}
		}
		false
	}
}

fn bottom(areas: &[GridArea]) -> usize {
	areas
		.iter()
		.map(|area| area.row + area.row_span)
		.max()
		.unwrap_or(0)
}

fn report(doc: &mut Document, root: NodeId) {
	let areas = GridLayout::areas_of(doc, root).to_vec();
	doc.emit(root, GridLayoutChange { target: root, areas });
}

/// Ends the drag; without `keep` everything goes back.
fn end(doc: &mut Document, root: NodeId, keep: bool) {
	let changed = doc.update_component::<GridLayout, _>(root, |_, state| {
		let drag = state.drag.take()?;
		if !keep {
			state.areas = drag.areas;
			return Some(false);
		}
		Some(state.areas != drag.areas)
	});
	let Some(Some(changed)) = changed else {
		return;
	};
	doc.release_pointer_capture();
	if changed {
		report(doc, root);
	}
}

fn index_of(doc: &Document, root: NodeId, item: NodeId) -> Option<usize> {
	let state = doc.component_state::<GridLayout>(root)?;
	let index = state.items.iter().position(|parts| parts.item == item)?;
	(!state.areas[index].locked).then_some(index)
}

fn press(doc: &mut Document, root: NodeId, item: NodeId, resize: bool, ev: &mut Event) {
	if ev.button != PointerButton::Primary {
		return;
	}
	let Some(index) = index_of(doc, root, item) else {
		return;
	};
	// A control in the item keeps its press.
	let controls = doc.tab_stops(item);
	let on_control = doc
		.inclusive_ancestors(ev.target)
		.take_while(|&node| node != item)
		.any(|node| controls.contains(&node));
	if on_control {
		return;
	}
	ev.prevent();
	ev.stop();
	doc.focus(item);
	doc.set_pointer_capture(item);
	doc.update_component::<GridLayout, _>(root, |_, state| {
		let areas = state.areas.clone();
		state.drag = Some(Drag { index, resize, from: (ev.x, ev.y), by: (0.0, 0.0), areas });
	});
}

fn key(doc: &mut Document, root: NodeId, item: NodeId, ev: &mut Event) {
	// The keys of a control in the item are its own.
	if ev.target != item {
		return;
	}
	let dragging = doc
		.component_state::<GridLayout>(root)
		.is_some_and(|state| state.drag.is_some());
	match plain_key(ev) {
		Some(Key::Escape) if dragging => end(doc, root, false),
		Some(key @ (Key::Left | Key::Right | Key::Up | Key::Down)) if !dragging => {
			let Some(index) = index_of(doc, root, item) else {
				return;
			};
			let resize = ev.mods.shift;
			let changed =
				doc.update_component::<GridLayout, _>(root, |_, state| state.nudge(index, key, resize));
			if changed == Some(true) {
				report(doc, root);
			}
		},
		_ => return,
	}
	ev.prevent();
	ev.stop();
}

fn item(doc: &mut Document, root: NodeId) -> Parts {
	let [item, content, resize] = [Tag::Div; 3].map(|tag| doc.create(tag));
	for (node, part) in [(item, "item"), (content, "content"), (resize, "resize")] {
		doc.set_attr(node, "part", part);
	}
	doc.set_attr(item, "role", "group");
	doc.set_attr(item, "tabindex", "0");
	doc.append(item, content);
	doc.append(item, resize);
	doc.append(root, item);
	doc.on(resize, EventKind::PointerDown, move |doc, ev| press(doc, root, item, true, ev));
	doc.on(item, EventKind::PointerDown, move |doc, ev| press(doc, root, item, false, ev));
	doc.on(item, EventKind::PointerMove, move |doc, ev| {
		let (x, y) = (ev.x, ev.y);
		doc.update_component::<GridLayout, _>(root, |doc, state| {
			if let Some(drag) = &mut state.drag {
				drag.by = (x - drag.from.0, y - drag.from.1);
				state.follow(doc, root);
			}
		});
	});
	doc.on(item, EventKind::PointerUp, move |doc, _| end(doc, root, true));
	for kind in [EventKind::PointerCancel, EventKind::LostPointerCapture] {
		doc.on(item, kind, move |doc, _| end(doc, root, false));
	}
	doc.on(item, EventKind::KeyDown, move |doc, ev| key(doc, root, item, ev));
	Parts { item, content, resize }
}

impl RetainedComponent for GridLayout {
	type Action = GridLayoutChange;
	type Props<'a> = Self;
	type State = GridLayoutState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-grid-layout", &sheet!("../styles/grid.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, GridLayoutState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "group");
		doc.append(parent, root);
		let placeholder = doc.create(Tag::Div);
		doc.set_attr(placeholder, "part", "placeholder");
		doc.append(root, placeholder);
		let mut state =
			GridLayoutState { items: Vec::new(), areas: Vec::new(), placeholder, drag: None, props };
		state.sync(doc, root);
		(root, state)
	}

	fn patch(doc: &mut Document, root: NodeId, state: &mut GridLayoutState, props: Self) {
		let other = state.props.areas != props.areas || state.props.columns != props.columns;
		state.props = props;
		if other {
			state.sync(doc, root);
		}
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut GridLayoutState) {
		let GridLayout { columns, row_height, gap, .. } = state.props;
		let columns = columns.max(1);
		let row = row_height + gap;
		// `by` is where the pointer took it, in px.
		let place = |area: &GridArea, by: (f32, f32), grow: (f32, f32)| {
			format!(
				"left: calc((100% + {gap}px) / {columns} * {} + {}px); top: {}px; width: calc((100% + \
				 {gap}px) / {columns} * {} + {}px); height: {}px",
				area.col,
				by.0,
				area.row as f32 * row + by.1,
				area.col_span,
				grow.0 - gap,
				(area.row_span as f32).mul_add(row, grow.1 - gap).max(0.0),
			)
		};
		let none = (0.0, 0.0);
		for (index, (parts, area)) in state.items.iter().zip(&state.areas).enumerate() {
			let drag = state.drag.as_ref().filter(|drag| drag.index == index);
			let style = match drag {
				Some(drag) if drag.resize => place(&drag.areas[index], none, drag.by),
				Some(drag) => place(&drag.areas[index], drag.by, none),
				None => place(area, none, none),
			};
			doc.set_style(parts.item, style);
			doc.set_attr(parts.item, "data-dragging", drag.is_some());
			doc.set_attr(parts.item, "data-locked", area.locked);
			doc.set_attr(parts.item, "aria-label", area.id.clone());
			doc.set_attr(parts.resize, "hidden", area.locked);
		}
		let target = state.drag.as_ref().map(|drag| &state.areas[drag.index]);
		doc.set_attr(state.placeholder, "hidden", target.is_none());
		if let Some(area) = target {
			doc.set_style(state.placeholder, place(area, none, none));
		}
		let height = (bottom(&state.areas) as f32).mul_add(row, -gap).max(0.0);
		doc.set_style(root, format!("height: {height}px"));
		crate::set_label(doc, root, Some(&state.props.label));
	}
}

#[cfg(test)]
mod tests {
	use super::{GridArea, settle};

	fn places(areas: &[GridArea]) -> Vec<(usize, usize)> {
		areas.iter().map(|area| (area.col, area.row)).collect()
	}

	#[test]
	fn items_float_up_around_locked_ones_and_never_overlap() {
		let mut areas = vec![
			GridArea::new("a", (0, 5), (2, 2)),
			GridArea::new("b", (1, 5), (2, 1)),
			GridArea::new("lock", (0, 1), (1, 1)).locked(),
			GridArea::new("wide", (3, 0), (9, 1)),
		];
		settle(&mut areas, 4, None);
		assert_eq!(areas[3].col_span, 4, "no wider than the grid");
		assert_eq!(places(&areas), [(0, 2), (1, 4), (0, 1), (0, 0)]);
		for (i, a) in areas.iter().enumerate() {
			assert!(areas[i + 1..].iter().all(|b| !a.overlaps(b)));
		}
		let before = areas.clone();
		settle(&mut areas, 4, None);
		assert_eq!(areas, before, "settled stays settled");
	}

	#[test]
	fn the_moved_item_takes_the_place_of_another() {
		let mut areas = vec![GridArea::new("a", (0, 0), (2, 2)), GridArea::new("b", (0, 0), (2, 1))];
		settle(&mut areas, 2, Some(1));
		assert_eq!(places(&areas), [(0, 1), (0, 0)]);
	}
}
