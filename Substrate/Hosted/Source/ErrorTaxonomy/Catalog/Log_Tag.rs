//! # Hosted::ErrorTaxonomy::Catalog::Log_Tag: structured log tag for one code

/// Structured log tag for one code: `mountain.<tag>.<event>` yields `<tag>`;
/// every other code yields its first dotted segment.
pub fn Fn(Code: &'static str) -> &'static str {
	if let Some(Rest) = Code.strip_prefix("mountain.") {
		Rest.split('.').next().unwrap_or("mountain")
	} else {
		Code.split('.').next().unwrap_or("error")
	}
}
