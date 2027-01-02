//! # Hosted::ErrorTaxonomy::Render::Intern: intern one string into the shared projection pool

/// Intern one string into the shared pool and return its `u16` index.
pub(super) fn Fn<'a>(Pool: &mut Vec<&'a str>, Value: &'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}
