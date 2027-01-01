//! # Composite::Structure::Atlas::Atlas::Count: Atlas::Count

impl Atlas {

	/// Number of nodes.
	pub fn Count(&self) -> usize { self.Nodes.len() }
}

use super::AtlasAtlas as Atlas;

use crate::Vocabulary::Catalogue::Lookup::Count::Fn as Count;
