//! # Composite::Structure::Atlas::Node: Node

use crate::Vocabulary::Dialect::Dialect::Struct as Dialect;
use crate::Vocabulary::Export::Export::Struct as Export;
use crate::Structure::Atlas::Attributes::Fn as Attributes;

/// One node of the atlas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Stable identity, usually a path such as `Element/Exchange`.
	pub ID:String,

	/// Node kind, e.g. `Directory`, `File`, `Declaration`, `Dialect`,
	/// `Export`.
	pub Kind:String,

	/// Parent node id, or `None` for a root.
	pub Parent:Option<String>,

	/// Sorted attribute pairs.
	pub Attributes:Vec<(String, String)>,
}

pub mod Check;

pub mod New;

pub mod Text;
