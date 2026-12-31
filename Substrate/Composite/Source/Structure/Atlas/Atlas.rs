//! # Composite::Structure::Atlas::Atlas: Atlas

/// One sorted node set with its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasAtlas {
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

use crate::{
	Foundation::Seal::Digest::SealDigest as Digest,
	Structure::Atlas::Node::AtlasNode as Node,
};
