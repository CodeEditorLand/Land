//! # Composite::Structure::Proposal::Proposal::Text: Proposal::Text

/// The proposal's canonical text.
pub fn Fn(Proposal: &super::Struct) -> String {
	let mut Lines: Vec<String> = vec![format!(
		"Proposal|{}|{}|{}",
		Proposal.Body.ID, Proposal.Body.Owner, Proposal.Body.Title
	)];

	Lines.push(format!("Intent|{}", Proposal.Body.Intent));

	let mut Dialects: Vec<&Dialect> = Proposal.Body.Dialects.iter().collect();

	Dialects.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	for Each in Dialects {
		Lines.push(format!("Dialect|{}", Each.Text()));
	}

	let mut Exports: Vec<&Export> = Proposal.Body.Exports.iter().collect();

	Exports.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	for Each in Exports {
		Lines.push(format!("Export|{}", Each.Text()));
	}

	let mut Nodes: Vec<&Node::Struct> = Proposal.Body.Nodes.iter().collect();

	Nodes.sort_by(|Left, Right| Left.Body.ID.cmp(&Right.Body.ID));

	for Each in Nodes {
		Lines.push(format!("Node|{}", Node::Text::Fn(Each)));
	}

	let mut Constraints: Vec<&String> =
		Proposal.Body.Constraints.iter().collect();

	Constraints.sort();

	for Each in Constraints {
		Lines.push(format!("Constraint|{Each}"));
	}

	Lines.join("\n")
}

use crate::{
	Structure::Atlas::Node,
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};
