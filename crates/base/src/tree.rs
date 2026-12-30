//! Items within items, without a look.

use stencil_ui::{
	Document, Event, EventKind, Key, NodeId, Props, RetainedComponent, ScrollBlock, Sheet, Tag,
};

use crate::{collapsible::HIDDEN, group::plain_key};

/// An item of a [`Tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeItem {
	/// Identifies it in the tree.
	pub value:    String,
	/// Its text.
	pub label:    String,
	/// The items in it; one with any opens and closes.
	pub children: Vec<Self>,
}

impl TreeItem {
	/// An item with nothing in it.
	pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
		Self { value: value.into(), label: label.into(), children: Vec::new() }
	}

	/// Puts `children` in it.
	#[must_use]
	pub fn children(mut self, children: Vec<Self>) -> Self {
		self.children = children;
		self
	}
}

/// ```html
/// <div role="tree">
///   <div part="item" role="treeitem">
///     <span part="arrow"></span><span part="label"></span>
///   </div>
/// </div>
/// ```
///
/// The items are siblings: `--level` on each is how deep it is, from 0, for
/// CSS to indent by. `data-state` is `open`, `closed` or `leaf`;
/// `aria-selected` marks the chosen one. The app draws the arrow.
///
/// A click chooses an item and opens or closes it; one on the arrow only opens
/// or closes. The tree is one Tab stop: Up, Down, Home and End move, Right
/// opens or goes in, Left closes or goes out, Enter and Space choose.
///
/// Every item has its element, shown or not: for thousands of them use a
/// virtual list.
#[derive(Clone, Debug, Props)]
pub struct Tree {
	/// The items, each value once in the whole tree.
	items:            Vec<TreeItem>,
	/// Controls the chosen item; `""` chooses nothing.
	#[prop(into)]
	value:            Option<String>,
	/// The first choice of an uncontrolled tree.
	#[prop(into)]
	default_value:    String,
	/// Controls the values that are open.
	expanded:         Option<Vec<String>>,
	/// The first open values of an uncontrolled tree.
	default_expanded: Vec<String>,
	/// Accessible name.
	#[prop(into)]
	label:            Option<String>,
}

/// The user acted on a [`Tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeChange {
	/// Chose an item.
	Select {
		/// The tree.
		target: NodeId,
		/// The item.
		value:  String,
	},
	/// Opened or closed an item.
	Expand {
		/// The tree.
		target:   NodeId,
		/// The values asked to be open.
		expanded: Vec<String>,
	},
}

#[derive(Debug)]
struct Row {
	node:   NodeId,
	value:  String,
	parent: Option<usize>,
	leaf:   bool,
}

/// State of a mounted [`Tree`].
#[derive(Debug)]
pub struct TreeState {
	/// Every item, each before those in it.
	rows:     Vec<Row>,
	/// `rows` are of other items.
	stale:    bool,
	value:    String,
	expanded: Vec<String>,
	/// The value of the item focus was last on.
	current:  Option<String>,
	props:    Tree,
}

impl Tree {
	/// The value chosen in the tree mounted at `root`, or `""`.
	pub fn value_of(doc: &Document, root: NodeId) -> &str {
		doc.component_state::<Self>(root)
			.map_or("", |state| &state.value)
	}

	/// The open values of the tree mounted at `root`.
	pub fn expanded_of(doc: &Document, root: NodeId) -> &[String] {
		doc.component_state::<Self>(root)
			.map_or(&[], |state| &state.expanded)
	}
}

impl TreeState {
	fn is_open(&self, index: usize) -> bool {
		self.expanded.contains(&self.rows[index].value)
	}

	/// Whether everything around item `index` is open.
	fn shows(&self, index: usize) -> bool {
		let mut parent = self.rows[index].parent;
		while let Some(at) = parent {
			if !self.is_open(at) {
				return false;
			}
			parent = self.rows[at].parent;
		}
		true
	}

	/// The index of the item `node` is or is in.
	fn index_of(&self, doc: &Document, node: NodeId) -> Option<usize> {
		doc.inclusive_ancestors(node)
			.find_map(|n| self.rows.iter().position(|row| row.node == n))
	}

	fn build(&mut self, doc: &mut Document, root: NodeId) {
		for row in self.rows.drain(..) {
			doc.remove(row.node);
		}
		let items = std::mem::take(&mut self.props.items);
		self.add(doc, root, &items, None, 0);
		self.props.items = items;
	}

	fn add(
		&mut self,
		doc: &mut Document,
		root: NodeId,
		items: &[TreeItem],
		parent: Option<usize>,
		level: usize,
	) {
		for (i, item) in items.iter().enumerate() {
			let node = doc.create(Tag::Div);
			doc.set_attr(node, "part", "item");
			doc.set_attr(node, "role", "treeitem");
			doc.set_attr(node, "aria-level", (level + 1).to_string());
			doc.set_attr(node, "aria-setsize", items.len().to_string());
			doc.set_attr(node, "aria-posinset", (i + 1).to_string());
			doc.set_style(node, format!("--level: {level}"));
			for part in ["arrow", "label"] {
				let span = doc.create(Tag::Span);
				doc.set_attr(span, "part", part);
				doc.append(node, span);
				if part == "label" {
					doc.append_text(span, &item.label);
				} else {
					doc.set_attr(span, "aria-hidden", "true");
				}
			}
			doc.append(root, node);
			let index = self.rows.len();
			let leaf = item.children.is_empty();
			self
				.rows
				.push(Row { node, value: item.value.clone(), parent, leaf });
			self.add(doc, root, &item.children, Some(index), level + 1);
		}
	}
}

fn select(doc: &mut Document, root: NodeId, index: usize) {
	let changed = doc.update_component::<Tree, _>(root, |_, state| {
		let value = state.rows[index].value.clone();
		let changed = value != state.value;
		if state.props.value.is_none() {
			state.value.clone_from(&value);
		}
		changed.then_some(value)
	});
	if let Some(Some(value)) = changed {
		doc.emit(root, TreeChange::Select { target: root, value });
	}
}

/// Opens item `index` or closes it.
fn toggle(doc: &mut Document, root: NodeId, index: usize) {
	let changed = doc.update_component::<Tree, _>(root, |_, state| {
		let row = &state.rows[index];
		if row.leaf {
			return None;
		}
		let mut expanded = state.expanded.clone();
		if state.is_open(index) {
			expanded.retain(|value| *value != row.value);
		} else {
			expanded.push(row.value.clone());
		}
		if state.props.expanded.is_none() {
			state.expanded.clone_from(&expanded);
		}
		Some(expanded)
	});
	if let Some(Some(expanded)) = changed {
		doc.emit(root, TreeChange::Expand { target: root, expanded });
	}
}

fn focus(doc: &mut Document, root: NodeId, index: usize) {
	doc.update_component::<Tree, _>(root, |doc, state| {
		let row = &state.rows[index];
		state.current = Some(row.value.clone());
		doc.focus(row.node);
		doc.scroll_into_view(row.node, ScrollBlock::Nearest);
	});
}

fn key(doc: &mut Document, root: NodeId, ev: &mut Event) {
	let Some(state) = doc.component_state::<Tree>(root) else {
		return;
	};
	let Some(at) = doc.focused().and_then(|node| state.index_of(doc, node)) else {
		return;
	};
	let len = state.rows.len();
	let (row, open) = (&state.rows[at], state.is_open(at));
	let to = match plain_key(ev) {
		Some(Key::Down) => (at + 1..len).find(|&i| state.shows(i)),
		Some(Key::Up) => (0..at).rev().find(|&i| state.shows(i)),
		Some(Key::Home) => Some(0),
		Some(Key::End) => (0..len).rev().find(|&i| state.shows(i)),
		Some(Key::Right) if open && !row.leaf => Some(at + 1),
		Some(Key::Left) if row.leaf || !open => row.parent,
		Some(Key::Left | Key::Right) => {
			toggle(doc, root, at);
			None
		},
		Some(Key::Enter | Key::Space) => {
			if !ev.repeat {
				select(doc, root, at);
			}
			None
		},
		_ => return,
	};
	ev.prevent();
	ev.stop();
	if let Some(to) = to {
		focus(doc, root, to);
	}
}

impl RetainedComponent for Tree {
	type Action = TreeChange;
	type Props<'a> = Self;
	type State = TreeState;

	const SHEET: Option<(&'static str, &'static Sheet)> = Some(("base-tree", &HIDDEN));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, TreeState) {
		let root = doc.create(Tag::Div);
		doc.set_attr(root, "role", "tree");
		doc.append(parent, root);
		doc.on(root, EventKind::Click, move |doc, ev| {
			let target = ev.target;
			let Some(index) = doc
				.component_state::<Self>(root)
				.and_then(|state| state.index_of(doc, target))
			else {
				return;
			};
			focus(doc, root, index);
			let arrow = doc
				.attr(target, "part")
				.and_then(|part| part.text())
				.is_some_and(|part| part == "arrow");
			if !arrow {
				select(doc, root, index);
			}
			toggle(doc, root, index);
		});
		doc.on(root, EventKind::KeyDown, move |doc, ev| key(doc, root, ev));
		let value = props.value.as_ref().unwrap_or(&props.default_value).clone();
		let expanded = props
			.expanded
			.as_ref()
			.unwrap_or(&props.default_expanded)
			.clone();
		(root, TreeState { rows: Vec::new(), stale: true, value, expanded, current: None, props })
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut TreeState, props: Self) {
		state.stale |= state.props.items != props.items;
		if let Some(value) = &props.value {
			state.value.clone_from(value);
		}
		if let Some(expanded) = &props.expanded {
			state.expanded.clone_from(expanded);
		}
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut TreeState) {
		let within = doc.focused_within(root).is_some();
		let rebuilt = std::mem::take(&mut state.stale);
		if rebuilt {
			state.build(doc, root);
		}
		let shown: Vec<_> = (0..state.rows.len()).map(|i| state.shows(i)).collect();
		let find = |value: &str| {
			let at = state.rows.iter().position(|row| row.value == value)?;
			// In a closed item, the outermost closed one stands for it.
			std::iter::successors(Some(at), |&i| state.rows[i].parent).find(|&i| shown[i])
		};
		let stop = state
			.current
			.as_deref()
			.and_then(find)
			.or_else(|| find(&state.value))
			.unwrap_or(0);
		for (i, row) in state.rows.iter().enumerate() {
			let open = state.is_open(i);
			doc.set_attr(row.node, "hidden", !shown[i]);
			doc.set_attr(row.node, "tabindex", if i == stop { "0" } else { "-1" });
			doc.set_attr(row.node, "aria-selected", crate::aria(row.value == state.value));
			let data = match (row.leaf, open) {
				(true, _) => "leaf",
				(false, true) => "open",
				(false, false) => "closed",
			};
			doc.set_attr(row.node, "data-state", data);
			if !row.leaf {
				doc.set_attr(row.node, "aria-expanded", crate::aria(open));
			}
		}
		// Focus never stays on an item that went away.
		if within && let Some(row) = state.rows.get(stop) {
			doc.focus(row.node);
		}
		crate::set_label(doc, root, state.props.label.as_deref());
	}
}
