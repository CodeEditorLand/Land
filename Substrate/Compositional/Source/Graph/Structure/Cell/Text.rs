//! # Graph::Structure::Cell::Text: Cell::Text

/// The cell's canonical description that the digest covers.
pub fn Fn(Cell:&super::Struct) -> String {

	let mut Text = Hosted::Text::Builder::TextBuilderRow::New();

	Text.Line(&format!("cell\t{}", Cell.Body.ID));

	for Port in &Cell.Body.Ports {
		Text.Line(&format!(
			"port\t{}\t{}\t{}",

			Port.Body.Name,

			Port.Body.Direction.As_Str(),

			Port.Body.Kind.As_Str()
		));
	}

	for Attribute in &Cell.Body.Attributes {
		Text.Line(&format!(
			"attr\t{}\t{}",

			Attribute.Body.Name, Attribute.Body.Value
		));
	}

	Text.Line(&format!("body\t{}", Cell.Body.Body));

	Text.Line(&format!("bitstream\t{}", Cell.Body.Bitstream));

	Text.Finish()
}
