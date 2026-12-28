//! # Hosted::Template::Placeholder: substitute `{{Name}}` placeholders
//!
//! ## Contract
//!
//! - `Fn(<Template>, <Values>) -> Result<String, String>`: scans `<Template>`
//!   once left to right; every `{{Name}}` is replaced by the value whose key
//!   equals `Name.trim()`. `Name` must be non-empty and contain only ASCII
//!   alphanumerics, `_`, `.` or `-`.
//! - An unclosed `{{`, an empty or invalid name, or a name absent from
//!   `<Values>` is refused with a message naming the placeholder and byte
//!   offset. The first matching value wins; inserted values are not rescanned.
//! - `MUST` return `<Template>` unchanged when it contains no `{{`.
//!
//! ## Limits
//!
//! - No escape syntax for a literal `{{Name}}`; pass it through a value or
//!   build the text around the placeholder instead.
//! - No conditionals, loops, filters or nested placeholders.

/// Replaces every `{{Name}}` placeholder in `Template` with its value.
pub fn Fn(Template:&str, Values:&[(&str, &str)]) -> Result<String, String> {

	let mut Rendered = String::with_capacity(Template.len());

	let mut Cursor = 0usize;

	while let Some(Relative) = Template[Cursor..].find("{{") {
		let Open = Cursor + Relative;

		Rendered.push_str(&Template[Cursor..Open]);

		let After_Open = Open + 2;

		let Some(Relative_Close) = Template[After_Open..].find("}}") else {
			return Err(format!("unclosed placeholder at byte {Open}"));
		};

		let Close = After_Open + Relative_Close;

		let Raw_Name = &Template[After_Open..Close];

		let Name = Raw_Name.trim();

		let Valid = !Name.is_empty()

			&& Name.chars().all(|Character| {
				Character.is_ascii_alphanumeric()

					|| matches!(Character, '_' | '.' | '-')
			});

		if !Valid {
			return Err(format!(
				"invalid placeholder '{{{{{Raw_Name}}}}}' at byte {Open}"
			));
		}

		match Values.iter().find(|(Key, _)| *Key == Name) {
			Some((_, Value)) => Rendered.push_str(Value),

			None => {
				return Err(format!(
					"unknown placeholder '{Name}' at byte {Open}"
				));
			},
		}

		Cursor = Close + 2;
	}

	Rendered.push_str(&Template[Cursor..]);

	Ok(Rendered)
}
