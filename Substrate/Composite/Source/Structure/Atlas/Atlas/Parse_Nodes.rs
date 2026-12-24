//! # Composite::Structure::Atlas::Atlas::Parse_Nodes: Atlas::Parse_Nodes

use super::Struct as Atlas;
use crate::Structure::Atlas::Node::Struct as Node;
use crate::Structure::Atlas::Attributes::Fn as Attributes;

impl Atlas {
	/// Parse canonical node lines, with an optional parent for empty parents.
	pub fn Parse_Nodes(
		Text:&str,

		Base:Option<&str>,
	) -> Result<Vec<Node>, String> {
		let mut Nodes:Vec<Node> = Vec::new();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Parts:Vec<&str> = Line.splitn(4, '|').collect();

			if Parts.len() != 4 {
				return Err(format!("malformed atlas line: {Line}"));
			}

			let mut Attributes:Vec<(String, String)> = Vec::new();

			if !Parts[3].is_empty() {
				for Pair in Parts[3].split(',') {
					let Some((Key, Value)) = Pair.split_once('=') else {
						return Err(format!(
							"malformed atlas attribute `{Pair}`"
						));
					};

					Attributes.push((Key.to_string(), Value.to_string()));
				}
			}

			Attributes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

			Nodes.push(Node {
				ID:Parts[0].to_string(),

				Kind:Parts[1].to_string(),

				Parent:match Parts[2] {
					"" => Base.map(ToString::to_string),

					Other => Some(Other.to_string()),
				},

				Attributes,
			});
		}

		Ok(Nodes)
	}
}
