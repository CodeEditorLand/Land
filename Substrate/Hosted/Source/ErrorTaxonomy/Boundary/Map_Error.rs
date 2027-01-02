//! # Hosted::ErrorTaxonomy::Boundary::Map_Error: map a Display error into a typed failure

/// Map any `Display` error result into `Result<T, Failure>` through the same
/// classification as `Map_Result`.
pub fn Fn<T, E: std::fmt::Display>(
	Result: Result<T, E>,

	Fallback: &str,
) -> Result<T, super::super::Failure::Struct> {
	Result.map_err(|Error| {
		super::super::Failure::Struct::From_Text(Error.to_string(), Fallback)
	})
}
