//! # Composite::Structure::Atlas::Atlas: Atlas

use crate::Structure::Atlas::Node::Struct as Node;
use crate::Foundation::Seal::Digest::Type as Digest;

/// One sorted node set with its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Nodes sorted by id.
	pub Nodes:Vec<Node>,

	/// SHA-256 over the canonical text.
	pub Digest:String,
}

pub mod Check;

pub mod Children;

pub mod Count;

pub mod Depth;

pub mod Find;

pub mod New;

pub mod Parse;

pub mod Parse_Nodes;

pub mod Text;
