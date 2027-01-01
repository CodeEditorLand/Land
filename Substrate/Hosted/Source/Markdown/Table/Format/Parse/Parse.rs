//! # Hosted::Markdown::Table::Format::Parse::Parse: parse one markup-table block
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Option<Markup::Node::MarkupNode>`: the tree one `<table>`
//!   block parses into, or none when it has no root.
//!
//! ## Limits
//!
//! - Tolerant scan; no validation of nesting beyond the stack.

/// The tree one `<table>` block parses into, or none when it has no root.
pub(in crate::Markdown::Table::Format) fn Fn(
	Source:&str,
) -> Option<super::super::Markup::Node::MarkupNode> {

	let mut Root:Option<super::super::Markup::Node::MarkupNode> = None;

	let mut Stack:Vec<super::super::Markup::Node::MarkupNode> = Vec::new();

	let mut At = 0usize;

	while At < Source.len() {
		if !Source[At..].starts_with('<') {
			let End = match Source[At..].find('<') {
				Some(End) => At + End,

				None => Source.len(),
			};

			super::super::Markup::Append::Fn(
				&mut Root,

				&mut Stack,

				super::super::Markup::Literal::Fn(Source[At..End].to_string()),
			);

			At = End;

			continue;
		}

		if Source[At..].starts_with("<!--") {
			At = match Source[At..].find("-->") {
				Some(End) => At + End + 3,

				None => Source.len(),
			};

			continue;
		}

		if Source[At..].starts_with("<!") || Source[At..].starts_with("<?") {
			At = match Source[At..].find('>') {
				Some(End) => At + End + 1,

				None => Source.len(),
			};

			continue;
		}

		let Some(Stop) = super::End::Fn(Source, At) else {
			break;
		};

		if Source[At..].starts_with("</") {
			if match Stack.last() {
				Some(Top) => {
					Top.Name == Source[At + 2..Stop].trim().to_ascii_lowercase()
				},

				None => false,
			} {
				super::super::Markup::Shut::Fn(&mut Root, &mut Stack);
			}

			At = Stop + 1;

			continue;
		}

		super::super::Markup::Append::Fn(
			&mut Root,

			&mut Stack,

			super::Element::Fn(&Source[At + 1..Stop]),
		);

		At = Stop + 1;
	}

	Root
}
