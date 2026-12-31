//! # Composite::Structure::Proposal::Proposal: Proposal

/// One feature idea expressed in the codebase's own vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalProposal {
	/// Stable proposal id.
	pub ID:String,

	/// Short human title.
	pub Title:String,

	/// What the idea is for.
	pub Intent:String,

	/// Owning Element or owner namespace.
	pub Owner:String,

	/// Proposed dialects (new or reused).
	pub Dialects:Vec<Dialect>,

	/// Proposed export records (new or reused).
	pub Exports:Vec<Export>,

	/// Proposed Atlas nodes (new or reused).
	pub Nodes:Vec<Node>,

	/// Free-form constraints on the proposal.
	pub Constraints:Vec<String>,

	/// SHA-256 over the canonical text.
	pub Digest:String,
}

pub mod Check;

pub mod Check_Shape;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::{
	Foundation::Seal::Digest::SealDigest as Digest,
	Structure::Atlas::{Atlas::AtlasAtlas as Atlas, Node::AtlasNode as Node},
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};
