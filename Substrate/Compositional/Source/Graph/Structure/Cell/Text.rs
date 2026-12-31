//! # Graph::Structure::Cell::Text: Cell::Text

impl Cell {
	/// The cell's canonical description that the digest covers.
	pub fn Text(&self) -> String {
		let mut Text = Hosted::Text::Builder::TextBuilderRow::New();

		Text.Line(&format!("cell	{}", self.ID));

		for Port in &self.Ports {
			Text.Line(&format!(
				"port	{}	{}	{}",
				Port.Name,
				Port.Direction.Name(),
				Port.Kind.Name()
			));
		}

		for Attribute in &self.Attributes {
			Text.Line(&format!("attr	{}	{}", Attribute.Name, Attribute.Value));
		}

		Text.Line(&format!("body	{}", self.Body));

		Text.Line(&format!("bitstream	{}", self.Bitstream));

		Text.Finish()
	}
}

use super::StructureCell as Cell;
use crate::Graph::Structure::{
	Attribute::StructureAttribute as Attribute,
	Port::StructurePort as Port,
};
