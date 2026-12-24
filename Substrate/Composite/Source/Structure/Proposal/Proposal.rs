//! # Composite::Structure::Proposal::Proposal: Proposal

/// One feature idea expressed in the codebase's own vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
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

use crate::Vocabulary::Dialect::Dialect::Struct as Dialect;
use crate::Vocabulary::Export::Export::Struct as Export;
use crate::Structure::Atlas::Atlas::Struct as Atlas;
use crate::Structure::Atlas::Node::Struct as Node;
use crate::Foundation::Seal::Digest::Type as Digest;
