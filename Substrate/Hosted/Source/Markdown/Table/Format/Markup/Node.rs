//! # Hosted::Markdown::Table::Format::Markup::Node: one markup-table node
//!
//! ## Contract
//!
//! - `MarkupNode`: one element or text node of a markup table.
//!
//! ## Limits
//!
//! - Private to `Markdown::Table::Format`; a plain data shape.

/// One element or text node of a markup table.
pub(in crate::Markdown::Table::Format) struct MarkupNode {
	/// The lowercased element name, or empty for a text node.
	pub(in crate::Markdown::Table::Format) Name: String,

	/// The element's attributes as `(key, value)` pairs, in source order.
	pub(in crate::Markdown::Table::Format) Attrs: Vec<(String, String)>,

	/// True when the element closes in place and has no children.
	pub(in crate::Markdown::Table::Format) SelfClosing: bool,

	/// The element's child nodes, in source order.
	pub(in crate::Markdown::Table::Format) Children: Vec<MarkupNode>,

	/// The node's text, when it is a text node.
	pub(in crate::Markdown::Table::Format) Text: Option<String>,
}
