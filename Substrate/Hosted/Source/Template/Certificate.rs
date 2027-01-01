//! # Hosted::Template::Certificate: deterministic certificate text rendering
//!
//! ## Contract
//!
//! - `Fn(<Template>, <Values>) -> Result<String, String>`: renders through
//!   `Render::Fn` with `Mode::JSON` escaping and guarantees exactly one
//!   trailing newline (`Land.Certificate/1` artifact convention).
//! - `MUST` be deterministic and propagate `Render` errors unchanged.
//!
//! ## Limits
//!
//! - Renders the supplied template only; it does not compute certificate
//!   digests, keys or provenance fields (`Hosted::Certificate` owns those).

/// Renders certificate text with JSON-escaped values and one trailing newline.
pub fn Fn(Template: &str, Values: &[(&str, &str)]) -> Result<String, String> {
	let Rendered = super::Render::Fn(
		Template,
		Values,
		&super::Mode::TemplateModeEnum::JSON,
	)?;

	if Rendered.ends_with('\n') {
		Ok(Rendered)
	} else {
		Ok(format!("{Rendered}\n"))
	}
}
