//! # Lexical::Declare::Index: the declaration lookup index
//!
//! ## Contract
//!
//! - One map per block MUST map atom/shape name to declaration for folder
//!   lookup.
//! - An arity-blind atom hit MUST be refused (atoms keyed by name and filtered
//!   by arity); a mutable view MUST be refused.
//!
//! ## Limits
//!
//! - Lookup is proportional to name length, not declaration count.
//! - Borrows declarations; never owns them.

pub mod Atom;

pub mod New;

pub mod Shape;

/// A borrowed lookup over one block's atoms and shapes.
pub struct DeclareIndex<'a> {
	/// Atoms grouped by name; a name may carry several arities.
	pub Atom: BBTreeMap<&'a str, Vec<&'a Declaration>>,

	/// Shapes by name.
	pub Shape: BBTreeMap<&'a str, &'a Declaration>,
}

use bbtree::unsync::BBTreeMap;

use crate::Declare::Block::Declaration::BlockDeclaration as Declaration;
