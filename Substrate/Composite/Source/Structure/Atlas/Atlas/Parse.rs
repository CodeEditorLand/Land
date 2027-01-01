//! # Composite::Structure::Atlas::Atlas::Parse: Atlas::Parse

impl Atlas {

	/// Parse canonical text back into an atlas.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		Self::New(Self::Parse_Nodes(Text, None)?)
	}
}

use super::AtlasAtlas as Atlas;
