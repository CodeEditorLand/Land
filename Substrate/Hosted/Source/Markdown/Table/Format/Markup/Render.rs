//! # Hosted::Markdown::Table::Format::Markup::Render: lines one node renders as
//!
//! ## Contract
//!
//! - `Fn(<Node>, <Depth>) -> Vec<String>`: the lines one node renders as, one
//!   tab per level of depth.
//!
//! ## Limits
//!
//! - Uses `Text::Strip::Fn`, `Text::Emit::Fn` and `Markdown::Inline::Tag::Fn`.

/// The lines one node renders as, one tab per level of depth.
pub(in crate::Markdown::Table::Format) fn Fn(
	Node:&super::Node::MarkupNode,

	Depth:usize,
) -> Vec<String> {

	let mut Lines:Vec<String> = Vec::new();

	let Indent = "\t".repeat(Depth);

	match &Node.Text {
		Some(Text) => {
			let Stripped = super::super::Text::Strip::Fn(Text);

			if !Stripped.is_empty() {
				Lines.push(format!(
					"{}{}",

					Indent,

					super::super::Text::Emit::Fn(&Stripped)
				));
			}

			return Lines;
		},

		None => {},
	}

	match Node.SelfClosing {
		true => {
			Lines.push(format!(
				"{}{}",

				Indent,

				crate::Markdown::Inline::Tag::Fn(&Node.Name, &Node.Attrs, true)
			));

			return Lines;
		},

		false => {},
	}

	match Node.Children.len() == 1 && Node.Children[0].Text.is_some() {
		true => {
			let Stripped = super::super::Text::Strip::Fn(
				Node.Children[0].Text.as_deref().unwrap_or(""),
			);

			let Open = format!(
				"{}{}",

				Indent,

				crate::Markdown::Inline::Tag::Fn(
					&Node.Name,

					&Node.Attrs,

					false
				)
			);

			match Stripped.is_empty() {
				true => {
					Lines.push(Open);

					Lines.push(format!("{}</{}>", Indent, Node.Name));
				},

				false => {
					Lines.push(Open);

					Lines.push(format!(
						"{}	{}",

						Indent,

						super::super::Text::Emit::Fn(&Stripped)
					));

					Lines.push(format!("{}</{}>", Indent, Node.Name));
				},
			}
		},

		false => {
			Lines.push(format!(
				"{}{}",

				Indent,

				crate::Markdown::Inline::Tag::Fn(
					&Node.Name,

					&Node.Attrs,

					false
				)
			));

			for Each in &Node.Children {
				Lines.extend(super::Render::Fn(Each, Depth + 1));
			}

			Lines.push(format!("{}</{}>", Indent, Node.Name));
		},
	}

	Lines
}
