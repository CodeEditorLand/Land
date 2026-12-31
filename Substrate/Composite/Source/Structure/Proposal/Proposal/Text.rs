//! # Composite::Structure::Proposal::Proposal::Text: Proposal::Text

impl Proposal {
	/// The proposal's canonical text.
	pub fn Text(&self) -> String {
		let mut Lines:Vec<String> =
			vec![format!("Proposal|{}|{}|{}", self.ID, self.Owner, self.Title)];

		Lines.push(format!("Intent|{}", self.Intent));

		let mut Dialects:Vec<&Dialect> = self.Dialects.iter().collect();

		Dialects.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

		for Each in Dialects {
			Lines.push(format!("Dialect|{}", Each.Text()));
		}

		let mut Exports:Vec<&Export> = self.Exports.iter().collect();

		Exports.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		for Each in Exports {
			Lines.push(format!("Export|{}", Each.Text()));
		}

		let mut Nodes:Vec<&Node> = self.Nodes.iter().collect();

		Nodes.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		for Each in Nodes {
			Lines.push(format!("Node|{}", Each.Text()));
		}

		let mut Constraints:Vec<&String> = self.Constraints.iter().collect();

		Constraints.sort();

		for Each in Constraints {
			Lines.push(format!("Constraint|{Each}"));
		}

		Lines.join("\n")
	}
}

use super::ProposalProposal as Proposal;
use crate::{
	Structure::Atlas::Node::AtlasNode as Node,
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};
