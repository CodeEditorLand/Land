//! # Composite::Structure::Proposal::Proposal::Parse: Proposal::Parse

impl Proposal {
	/// Parse one proposal from its canonical text.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Lines = Text.lines();

		let Some(First) = Lines.next() else {
			return Err(String::from("empty proposal text"));
		};

		let Parts:Vec<&str> = First.splitn(4, '|').collect();

		if Parts.len() != 4 || Parts[0] != "Proposal" {
			return Err(format!("malformed proposal header: {First}"));
		}

		let ID = Parts[1];

		let Owner = Parts[2];

		let Title = Parts[3];

		let mut Intent = String::new();

		let mut Dialects:Vec<Dialect> = Vec::new();

		let mut Exports:Vec<Export> = Vec::new();

		let mut Nodes:Vec<Node> = Vec::new();

		let mut Constraints:Vec<String> = Vec::new();

		for Line in Lines {
			let Some((Tag, Value)) = Line.split_once('|') else {
				return Err(format!("malformed proposal line: {Line}"));
			};

			match Tag {
				"Intent" => Intent = Value.to_string(),

				"Dialect" => {
					Dialects.push(Dialect::Parse(Value).ok_or_else(|| {
						format!("invalid proposal dialect: {Value}")
					})?);
				},

				"Export" => {
					Exports.push(Export::Parse(Value).ok_or_else(|| {
						format!("invalid proposal export: {Value}")
					})?);
				},

				"Node" => {
					let mut Parsed =
						crate::Structure::Atlas::Atlas::AtlasAtlas::Parse_Nodes(
							Value, None,
						)
						.map_err(|Why| {
							format!("invalid proposal node: {Why}")
						})?;

					if Parsed.len() != 1 {
						return Err(format!(
							"proposal node line is not one node: {Value}"
						));
					}

					Nodes.push(Parsed.remove(0));
				},

				"Constraint" => Constraints.push(Value.to_string()),

				_ => return Err(format!("unknown proposal tag `{Tag}`")),
			}
		}

		Self::New(
			ID,
			Title,
			&Intent,
			Owner,
			Dialects,
			Exports,
			Nodes,
			Constraints,
		)
	}
}

use super::ProposalProposal as Proposal;
use crate::{
	Structure::Atlas::{Atlas::AtlasAtlas as Atlas, Node::AtlasNode as Node},
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};
