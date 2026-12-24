//! # Composite::Structure::Atlas::Atlas::Count: Atlas::Count

use super::Struct as Atlas;
use crate::Vocabulary::Catalogue::Lookup::Count::Fn as Count;

impl Atlas {
	/// Number of nodes.
	pub fn Count(&self) -> usize { self.Nodes.len() }
}
