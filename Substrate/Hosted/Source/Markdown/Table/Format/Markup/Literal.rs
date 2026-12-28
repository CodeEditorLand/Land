//! # Hosted::Markdown::Table::Format::Markup::Literal: one text node
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Node::Struct`: one text node.
//!
//! ## Limits
//!
//! - No child nodes and no attributes.

/// One text node.
pub(in crate::Markdown::Table::Format) fn Fn(
	Text:String,
) -> super::Node::Struct {

	super::Node::Struct {
		Attrs:Vec::new(),

		Children:Vec::new(),

		Name:String::new(),

		SelfClosing:false,

		Text:Some(Text),
	}
}
