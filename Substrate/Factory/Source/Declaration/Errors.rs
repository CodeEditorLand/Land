//! # Factory::Declaration::Errors: every error declaration in one source
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<Vec<ErrorDeclaration::Struct>, String>`: every
//!   `Declare! { Error Name { Code: ..., Message: ..., ... } }` block.
//! - A duplicate error name or code MUST be refused naming the duplicate.
//!
//! ## Limits
//!
//! - Non-`Error` declarations are skipped.

/// Every `Declare! { Error Name { Code: ..., Message: ..., ... } }` block.
pub fn Fn(Source:&str) -> Result<Vec<super::ErrorDeclaration::Struct>, String> {

	let mut Out:Vec<super::ErrorDeclaration::Struct> = Vec::new();

	let mut Names:Vec<String> = Vec::new();

	let mut Codes:Vec<String> = Vec::new();

	for Declaration in super::All::Fn(Source)? {
		if Declaration.Kind != "Error" {
			continue;
		}

		let Code = super::Unquote::Fn(
			&Declaration
				.Field
				.iter()
				.find(|Each| Each.Name == "Code")
				.map(|Each| Each.Value.clone())
				.ok_or_else(|| {
					format!("error `{}` needs `Code: ...`", Declaration.Name)
				})?,
		);

		let Message = super::Unquote::Fn(
			&Declaration
				.Field
				.iter()
				.find(|Each| Each.Name == "Message")
				.map(|Each| Each.Value.clone())
				.ok_or_else(|| {
					format!("error `{}` needs `Message: ...`", Declaration.Name)
				})?,
		);

		Evidential::Message::Code::Fn(&Code)?;

		Evidential::Message::Check::Fn(&Message)?;

		if Names.iter().any(|Each| Each == &Declaration.Name) {
			return Err(format!(
				"error `{}` is declared twice",

				Declaration.Name
			));
		}

		if Codes.iter().any(|Each| Each == &Code) {
			return Err(format!("error code `{Code}` is declared twice"));
		}

		Names.push(Declaration.Name.clone());

		Codes.push(Code.clone());

		Out.push(super::ErrorDeclaration::Struct {
			Code,

			Field:Declaration.Field,

			Message,

			Name:Declaration.Name,
		});
	}

	Ok(Out)
}
