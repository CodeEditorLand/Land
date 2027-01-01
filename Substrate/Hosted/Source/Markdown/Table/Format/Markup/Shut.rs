//! # Hosted::Markdown::Table::Format::Markup::Shut: close the innermost open element
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Stack>)`: closes the innermost open element, into its parent
//!   or into the root.
//!
//! ## Limits
//!
//! - Does nothing when the stack is empty.

/// Close the innermost open element, into its parent or into the root.
pub(in crate::Markdown::Table::Format) fn Fn(
	Root: &mut Option<super::Node::MarkupNode>,

	Stack: &mut Vec<super::Node::MarkupNode>,
) {
	let Some(Done) = Stack.pop() else {
		return;
	};

	match Stack.last_mut() {
		Some(Parent) => Parent.Children.push(Done),

		None => *Root = Some(Done),
	}
}
