//! # Composite::Structure::Proposal::Proposal: one proposal as a canonical Container row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<ProposalKind>` row: its
//!   typed fields (`ID`, `Title`, `Intent`, `Owner`, `Dialects`, `Exports`,
//!   `Nodes`, `Constraints`, `Digest`) live in `Body` and its identity is
//!   `NoticeID`.
//! - `New::Fn` sorts every collection and sets the canonical digest;
//!   `Check::Fn` refuses an empty header field, a delimiter, duplicate dialect
//!   names, export ids or node ids, duplicate constraints, an invalid
//!   descriptor or a stale digest.
//!
//! ## Limits
//!
//! - A pure value row; no Atlas diff, no owner routing, no persistence and no
//!   state.

pub mod Check;

pub mod Check_Shape;

pub mod New;

pub mod Parse;

pub mod Text;

/// Typed body of one proposal Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// Stable proposal id.
	pub ID: String,

	/// Short human title.
	pub Title: String,

	/// What the idea is for.
	pub Intent: String,

	/// Owning Element or owner namespace.
	pub Owner: String,

	/// Proposed dialects (new or reused).
	pub Dialects: Vec<Dialect>,

	/// Proposed export records (new or reused).
	pub Exports: Vec<Export>,

	/// Proposed Atlas nodes (new or reused).
	pub Nodes: Vec<Node>,

	/// Free-form constraints on the proposal.
	pub Constraints: Vec<String>,

	/// SHA-256 over the canonical text.
	pub Digest: Digest,
}

/// Validates one proposal row body.
pub fn Validate_Proposal(Body: &Body) -> Result<(), String> {
	Check_Shape::Fn(Body)
}

::Carrier::Define_Container_Kind!(
	ProposalKind,
	"Proposal",
	Body,
	Validate_Proposal
);

/// Canonical proposal Container row alias.
pub type Struct = ::Carrier::Container<ProposalKind>;

use crate::{
	Foundation::Seal::Digest::SealDigest as Digest,
	Structure::Atlas::Node::Struct as Node,
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};
