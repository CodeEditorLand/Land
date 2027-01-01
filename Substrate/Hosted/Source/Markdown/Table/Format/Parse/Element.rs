//! # Hosted::Markdown::Table::Format::Parse::Element: parse one start tag
//!
//! ## Contract
//!
//! - `Fn(<Body>) -> Markup::Node::MarkupNode`: the element one start tag opens.
//!
//! ## Limits
//!
//! - Tolerant attribute scan; no validation of attribute names.

/// The element one start tag opens.
pub(in crate::Markdown::Table::Format) fn Fn(
	Body:&str,
) -> super::super::Markup::Node::MarkupNode {

	let Bytes = Body.as_bytes();

	let mut At = 0usize;

	while At < Bytes.len()

		&& !Bytes[At].is_ascii_whitespace()

		&& Bytes[At] != b'/'
	{
		At += 1;
	}

	let Name = Body[..At].to_ascii_lowercase();

	let mut SelfClosing = false;

	let mut Attrs:Vec<(String, String)> = Vec::new();

	while At < Bytes.len() {
		let Each = Bytes[At];

		if Each.is_ascii_whitespace() {
			At += 1;

			continue;
		}

		if Each == b'/' {
			SelfClosing = true;

			At += 1;

			continue;
		}

		let Start = At;

		while At < Bytes.len()

			&& !Bytes[At].is_ascii_whitespace()

			&& Bytes[At] != b'='
			&& Bytes[At] != b'/'
		{
			At += 1;
		}

		let Key = Body[Start..At].to_ascii_lowercase();

		let mut Look = At;

		while Look < Bytes.len() && Bytes[Look].is_ascii_whitespace() {
			Look += 1;
		}

		let mut Value = String::new();

		if Look < Bytes.len() && Bytes[Look] == b'=' {
			At = Look + 1;

			while At < Bytes.len() && Bytes[At].is_ascii_whitespace() {
				At += 1;
			}

			if At < Bytes.len()

				&& (Bytes[At] == super::super::Text::Double::Const
					|| Bytes[At] == super::super::Text::Single::Const)

			{
				let Quote = Bytes[At];

				At += 1;

				let Start = At;

				while At < Bytes.len() && Bytes[At] != Quote {
					At += 1;
				}

				Value = Body[Start..At].to_string();

				At += 1;
			} else {
				let Start = At;

				while At < Bytes.len()

					&& !Bytes[At].is_ascii_whitespace()

					&& Bytes[At] != b'/'
				{
					At += 1;
				}

				Value = Body[Start..At].to_string();
			}
		}

		if Key.is_empty() {
			continue;
		}

		Attrs.push((Key, Value));
	}

	super::super::Markup::Node::MarkupNode {
		Attrs,

		SelfClosing:SelfClosing || super::super::Markup::Void::Fn(&Name),

		Children:Vec::new(),

		Name,

		Text:None,
	}
}
