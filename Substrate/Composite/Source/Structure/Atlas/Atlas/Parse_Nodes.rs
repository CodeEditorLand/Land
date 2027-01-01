//! # Composite::Structure::Atlas::Atlas::Parse_Nodes: Atlas::Parse_Nodes

impl Atlas {
	/// Parse canonical node lines, with an optional parent for empty parents.
	pub fn Parse_Nodes(
		Text: &str,

		Base: Option<&str>,
	) -> Result<Vec<Node::Struct>, String> {
		let mut Nodes: Vec<Node::Struct> = Vec::new();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Parts: Vec<&str> = Line.splitn(4, '|').collect();

			if Parts.len() != 4 {
				return Err(format!("malformed atlas line: {Line}"));
			}

			let mut Attributes: Vec<(&str, &str)> = Vec::new();

			if !Parts[3].is_empty() {
				for Pair in Parts[3].split(',') {
					let Some((Key, Value)) = Pair.split_once('=') else {
						return Err(format!(
							"malformed atlas attribute `{Pair}`"
						));
					};

					Attributes.push((Key, Value));
				}
			}

			let Parent = match Parts[2] {
				"" => Base,

				Other => Some(Other),
			};

			Nodes.push(Node::New::Fn(Parts[0], Parts[1], Parent, &Attributes));
		}

		Ok(Nodes)
	}
}

use super::AtlasAtlas as Atlas;
use crate::Structure::Atlas::Node;
