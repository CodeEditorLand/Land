//! # Composite::Material::Material::Parse: Material::Parse

/// Parse a material from its single-line text form.
pub fn Fn(Text: &str) -> Option<super::Struct> {
	let Parts: Vec<&str> = Text.split('|').collect();

	if Parts.len() != 5 {
		return None;
	}

	let Out = super::New::Fn(
		Parts[0],
		crate::Vocabulary::Catalogue::Division::CatalogueDivision::Find(
			Parts[1],
		)?,
		Parts[2],
		Parts[3],
		Parts[4],
	);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
