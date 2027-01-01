//! # Composite::Structure::Atlas::Atlas::Depth: Atlas::Depth

impl Atlas {
	/// Distance from the root, or `None` when the node is absent.
	pub fn Depth(&self, ID: &str) -> Option<usize> {
		let mut Current = self.Find(ID)?;

		let mut Depth = 0;

		while let Some(Parent) = &Current.Body.Parent {
			Current = self.Find(Parent)?;

			Depth += 1;

			if Depth > self.Nodes.len() {
				return None;
			}
		}

		Some(Depth)
	}
}

use super::AtlasAtlas as Atlas;
