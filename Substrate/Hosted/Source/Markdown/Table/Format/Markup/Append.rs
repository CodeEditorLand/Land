//! # Hosted::Markdown::Table::Format::Markup::Append: add one node to the tree
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Stack>, <Node>)`: adds one node to the tree the stack is
//!   building.
//!
//! ## Limits
//!
//! - Self-closing and text nodes attach to the current parent; others push.

/// Add one node to the tree the stack is building.
pub(in crate::Markdown::Table::Format) fn Fn(
	Root: &mut Option<super::Node::MarkupNode>,

	Stack: &mut Vec<super::Node::MarkupNode>,

	Node: super::Node::MarkupNode,
) {
	match Node.SelfClosing || Node.Text.is_some() {
		true => {
			match Stack.last_mut() {
				Some(Parent) => Parent.Children.push(Node),

				None => *Root = Some(Node),
			}
		},

		false => Stack.push(Node),
	}
}
