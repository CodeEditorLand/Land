//! # Hosted::Template::Substitute: resolve template holes as canonical typed Placeholder rows
//!
//! ## Contract
//!
//! - `Fn(<Template>, <Values>) -> Result<String, String>`: scans `<Template>`
//!   once left to right; every `{{Name}}` becomes one canonical
//!   `Carrier::Placeholder` typed hole (`Slot = Name`, `Expected = Text`,
//!   `State = Resolved`, `Resolution = value` or the canonical `Text/Empty`
//!   identity for an empty value, `Required = true`) and is replaced by the
//!   value whose key equals `Name.trim()`. `Name` must be non-empty and contain
//!   only ASCII alphanumerics, `_`, `.` or `-`.
//! - An unclosed `{{`, an empty or invalid name, or a name absent from
//!   `<Values>` is refused with a message naming the hole and byte offset. The
//!   first matching value wins; inserted values are not rescanned.
//! - Every hole is validated through `Carrier::Validate_Placeholder`; no local
//!   placeholder struct or parallel hole type exists.
//! - `MUST` return `<Template>` unchanged when it contains no `{{`.
//!
//! ## Limits
//!
//! - No escape syntax for a literal `{{Name}}`; pass it through a value or
//!   build the text around the hole instead.
//! - No conditionals, loops, filters or nested holes.

/// Replaces every `{{Name}}` template hole with its value through canonical
/// typed Placeholder rows.
pub fn Fn(Template: &str, Values: &[(&str, &str)]) -> Result<String, String> {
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

		let mut Hole: Carrier::Placeholder = Carrier::Placeholder::From_Body(
			format!("Template/Placeholder/{Name}@{Open}"),
			Carrier::PlaceholderFields::Struct {
				Slot: Name.to_string(),
				Expected: String::from("Text"),
				ExpectedContainer: String::from("Template"),
				State: Carrier::PlaceholderState::Enum::Unresolved,
				Resolution: String::new(),
				Fallback: String::new(),
				Required: true,
				Cardinality: String::from("1"),
				Constraints: String::from("ASCII alphanumeric _ . -"),
				Origin: Carrier::OriginFields {
					Source: String::from("Hosted::Template::Substitute"),
					..Default::default()
				},
				Provenance: String::from("Hosted::Template::Substitute"),
			},
		);

		Carrier::Validate_Placeholder(&Hole.Body)?;

		match Values.iter().find(|(Key, _)| *Key == Name) {
			Some((_, Value)) => {
				Hole.Resolve_Text(Value);

				Carrier::Validate_Placeholder(&Hole.Body)?;

				Rendered.push_str(Value);
			},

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
