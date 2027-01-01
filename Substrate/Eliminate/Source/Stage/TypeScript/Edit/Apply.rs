//! # Eliminate::Stage::TypeScript::Edit::Apply: apply the edits, refusing an overlap

/// Apply the edits, refusing an overlapping pair.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Edits: Vec<(usize, usize, String)>,
) -> Result<String, String> {
	let mut Sorted = Edits;

	Sorted.sort_by_key(|Each| Each.0);

	Hosted::Text::Splice::Fn(Source, &Sorted)
}
