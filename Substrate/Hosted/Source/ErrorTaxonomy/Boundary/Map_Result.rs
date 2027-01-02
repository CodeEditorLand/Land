//! # Hosted::ErrorTaxonomy::Boundary::Map_Result: map a Hosted-style result into a typed failure

/// Map a Hosted-style `Result<T, String>` into `Result<T, Failure>`: the
/// fallback code classifies errors that carry no recognizable code or phrase.
pub fn Fn<T>(
	Result: Result<T, String>,

	Fallback: &str,
) -> Result<T, super::super::Failure::Struct> {
	Result.map_err(|Text| {
		super::super::Failure::Struct::From_Text(Text, Fallback)
	})
}
