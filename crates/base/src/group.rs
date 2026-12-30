//! Controls that act as one: a single Tab stop, arrow keys between them.

use stencil_ui::{Document, Event, Key, NodeId, RetainedComponent};

/// A control of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
	pub node:     NodeId,
	pub value:    String,
	pub disabled: bool,
}

/// The controls of a group, in document order. They add themselves when they
/// mount; those removed since are dropped with the next change.
#[derive(Debug, Default)]
pub struct Members(Vec<Member>);

impl Members {
	/// Adds `member`, or updates it.
	pub fn set(&mut self, doc: &Document, root: NodeId, member: Member) {
		self
			.0
			.retain(|old| old.node != member.node && doc.is_attached(old.node));
		self.0.push(member);
		let mut order = Vec::new();
		collect(doc, root, &mut order);
		self
			.0
			.sort_by_key(|member| order.iter().position(|&node| node == member.node));
	}

	pub fn iter(&self) -> impl Iterator<Item = &Member> {
		self.0.iter()
	}

	/// The control Tab stops at: `preferred` if it can be used, else the first
	/// that can.
	pub fn tab_stop(&self, preferred: impl Fn(&Member) -> bool) -> Option<NodeId> {
		let mut enabled = self.0.iter().filter(|member| !member.disabled);
		let first = enabled.clone().next();
		enabled
			.find(|member| preferred(member))
			.or(first)
			.map(|member| member.node)
	}

	/// The control `key` moves to from the focused one, around the ends and
	/// past disabled ones.
	pub fn step(&self, doc: &Document, key: Key) -> Option<&Member> {
		let focused = doc.focused()?;
		let at = self.0.iter().position(|member| member.node == focused)?;
		let len = self.0.len();
		let enabled = |i: &usize| !self.0[*i].disabled;
		let next = match key {
			Key::Down | Key::Right => (1..len).map(|n| (at + n) % len).find(enabled),
			Key::Up | Key::Left => (1..len).map(|n| (at + len - n) % len).find(enabled),
			Key::Home => (0..len).find(enabled),
			Key::End => (0..len).rev().find(enabled),
			_ => None,
		};
		next.map(|i| &self.0[i])
	}
}

fn collect(doc: &Document, node: NodeId, out: &mut Vec<NodeId>) {
	for &child in doc.children(node) {
		out.push(child);
		collect(doc, child, out);
	}
}

/// The nearest `Group` around `node`.
pub fn of<Group: RetainedComponent>(doc: &Document, node: NodeId) -> Option<NodeId> {
	doc.ancestors(node)
		.find(|&ancestor| doc.component_state::<Group>(ancestor).is_some())
}

/// A key without a modifier, which is all that moves in a group.
pub fn plain_key(ev: &Event) -> Option<Key> {
	let plain = !ev.mods.primary && !ev.mods.secondary && !ev.mods.alt;
	ev.key.filter(|_| plain)
}
