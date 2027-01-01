//! # Syntactic::TypeScript::Emit::CSS_String: one lightningcss string literal

/// Render one CSS string literal through `lightningcss`.
///
/// # Errors
///
/// Returns `Fault::CSS` when the CSS printer refuses the string.
pub fn Fn(Text: &str) -> Result<String, Fault> {
	let Literal = lightningcss::values::string::CSSString::from(Text);

	Literal
		.to_css_string(lightningcss::printer::PrinterOptions::default())
		.map_err(|Each| Fault::CSS(Each.to_string()))
}

use lightningcss::traits::ToCss;

use crate::TypeScript::Emit::Fault::EmitFaultEnum as Fault;
