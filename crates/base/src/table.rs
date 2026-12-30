//! Rows under headers that sort, without a look.

use stencil_ui::{Document, EventKind, NodeId, Props, RetainedComponent, Sheet, Tag, sheet};

use crate::Button;

/// A column of a [`Table`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
	/// Identifies it in [`TableSort`].
	pub key:      String,
	/// Its header.
	pub label:    String,
	/// Its header is a button that sorts by it.
	pub sortable: bool,
}

impl TableColumn {
	/// A column that does not sort.
	pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
		Self { key: key.into(), label: label.into(), sortable: false }
	}

	/// Lets its header sort.
	#[must_use]
	pub const fn sortable(mut self) -> Self {
		self.sortable = true;
		self
	}
}

/// How the rows of a [`Table`] are ordered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
	/// The key of the column.
	pub key:        String,
	/// The largest comes first.
	pub descending: bool,
}

/// ```html
/// <table>
///   <thead><tr><th><button part="sort"></button></th></tr></thead>
///   <tbody></tbody>
/// </table>
/// ```
///
/// Children go in the body: `tr` of `td`, in the order the app sorted them.
/// The `th` that sorts has `data-state` and `aria-sort` `ascending` or
/// `descending`, the others that can have `none`. Pressing the one that sorts
/// turns the order around.
#[derive(Clone, Debug, Props)]
pub struct Table {
	/// The columns, each key once.
	columns:      Vec<TableColumn>,
	/// Controls the order the headers show.
	sort:         Option<TableSort>,
	/// The first order of an uncontrolled table.
	default_sort: Option<TableSort>,
	/// Accessible name.
	#[prop(into)]
	label:        Option<String>,
}

/// The user asked for another order of a [`Table`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSortChange {
	/// The table.
	pub target: NodeId,
	/// The order asked for.
	pub sort:   TableSort,
}

/// State of a mounted [`Table`].
#[derive(Debug)]
pub struct TableState {
	head:    NodeId,
	body:    NodeId,
	/// The `th` of the columns, by index.
	headers: Vec<NodeId>,
	/// `headers` are of other columns.
	stale:   bool,
	sort:    Option<TableSort>,
	props:   Table,
}

impl Table {
	/// The body of the table mounted at `root`, for its rows.
	pub fn body(doc: &Document, root: NodeId) -> Option<NodeId> {
		doc.component_state::<Self>(root).map(|state| state.body)
	}
}

fn press(doc: &mut Document, root: NodeId, index: usize) {
	let asked = doc.update_component::<Table, _>(root, |_, state| {
		let key = &state.props.columns[index].key;
		let descending = state
			.sort
			.as_ref()
			.is_some_and(|sort| sort.key == *key && !sort.descending);
		let sort = TableSort { key: key.clone(), descending };
		if state.props.sort.is_none() {
			state.sort = Some(sort.clone());
		}
		sort
	});
	if let Some(sort) = asked {
		doc.emit(root, TableSortChange { target: root, sort });
	}
}

impl RetainedComponent for Table {
	type Action = TableSortChange;
	type Props<'a> = Self;
	type State = TableState;

	const SHEET: Option<(&'static str, &'static Sheet)> =
		Some(("base-table", &sheet!("../styles/table.css")));

	fn mount(doc: &mut Document, parent: NodeId, props: Self) -> (NodeId, TableState) {
		let [root, top, head, body] =
			[Tag::Table, Tag::Thead, Tag::Tr, Tag::Tbody].map(|tag| doc.create(tag));
		doc.append(top, head);
		doc.append(root, top);
		doc.append(root, body);
		doc.append(parent, root);
		let sort = props.sort.clone().or_else(|| props.default_sort.clone());
		(root, TableState { head, body, headers: Vec::new(), stale: true, sort, props })
	}

	fn slot(_: &Document, _: NodeId, state: &TableState) -> NodeId {
		state.body
	}

	fn patch(_: &mut Document, _: NodeId, state: &mut TableState, props: Self) {
		state.stale |= state.props.columns != props.columns;
		if props.sort.is_some() {
			state.sort.clone_from(&props.sort);
		}
		state.props = props;
	}

	fn render(doc: &mut Document, root: NodeId, state: &mut TableState) {
		if std::mem::take(&mut state.stale) {
			for header in state.headers.drain(..) {
				doc.remove(header);
			}
			for (index, column) in state.props.columns.iter().enumerate() {
				let header = doc.create(Tag::Th);
				doc.append(state.head, header);
				let text = if column.sortable {
					let button = doc.mount_component::<Button>(header, Button::default());
					doc.set_attr(button, "part", "sort");
					doc.on(button, EventKind::Click, move |doc, _| press(doc, root, index));
					button
				} else {
					header
				};
				doc.append_text(text, &column.label);
				state.headers.push(header);
			}
		}
		for (column, &header) in state.props.columns.iter().zip(&state.headers) {
			if !column.sortable {
				continue;
			}
			let order = match &state.sort {
				Some(sort) if sort.key == column.key => {
					if sort.descending {
						"descending"
					} else {
						"ascending"
					}
				},
				_ => "none",
			};
			doc.set_attr(header, "data-state", order);
			doc.set_attr(header, "aria-sort", order);
		}
		crate::set_label(doc, root, state.props.label.as_deref());
	}
}
