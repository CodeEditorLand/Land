//! # Composite::Structure::Proposal::Proposal::New: Proposal::New

/// Build and check one proposal Container row, sorting every collection by
/// its key and setting the `Composite::Structure` origin.
pub fn Fn(
	ID: &str,

	Title: &str,

	Intent: &str,

	Owner: &str,

	mut Dialects: Vec<Dialect>,

	mut Exports: Vec<Export>,

	mut Nodes: Vec<Node>,

	mut Constraints: Vec<String>,
) -> Result<super::Struct, String> {
	Dialects.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Exports.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Nodes.sort_by(|Left, Right| Left.Body.ID.cmp(&Right.Body.ID));

	Constraints.sort();

	let Body = super::Body {
		ID: ID.to_string(),

		Title: Title.to_string(),

		Intent: Intent.to_string(),

		Owner: Owner.to_string(),

		Dialects,

		Exports,

		Nodes,

		Constraints,

		Digest: String::new(),
	};

	super::Check_Shape::Fn(&Body)?;

	let mut Out = super::ProposalKind::Row_Of(ID.to_string(), Body);

	Out.Origin = ::Carrier::OriginFields {
		Generator: String::from("Composite::Structure"),
		..Default::default()
	};

	let Digest = crate::Foundation::Seal::Digest_Of::Fn(&super::Text::Fn(&Out));

	Out.Body.Digest = Digest;

	Ok(Out)
}

use ::Carrier::ContainerRow;

use crate::{
	Structure::Atlas::Node::Struct as Node,
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};
