//! # Rail::Flag_From_Path: derive the cfg flag from a capability path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Ability, String>` MUST derive the `Ability` (name
//!   and `land_cap_*` flag) from a `Capability/<Name>` path.
//! - A raw `land_cap_*` flag, a path without `Capability/`, an empty name, or a
//!   name that is not an identifier MUST be refused.
//!
//! ## Limits
//!
//! - Static syntax sugar only; does not emit flags.

/// Derive the capability `Ability` from a `Capability/<Name>` path.
pub(crate) fn Fn(Path: &str) -> Result<super::Descriptor::Ability, String> {

	if Path.starts_with("land_cap_") {
		return Err(String::from(
			"raw `land_cap_*` flag refused; name a `Capability/<Name>` path \
			 instead",
		));
	}

	let Name = Path
		.strip_prefix("Capability/")
		.ok_or_else(|| String::from("expected a `Capability/<Name>` path"))?;

	if Name.is_empty() {
		return Err(String::from("capability path has no name"));
	}

	// The flag is handed to `proc_macro2::Ident::new`, which panics on a name
	// that is not an identifier; refuse it as a compile error instead.
	let mut Chars = Name.chars();

	if !(matches!(Chars.next(), Some(First) if First.is_ascii_alphabetic() || First == '_')
		&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_'))

	{
		return Err(format!(
			"capability name `{Name}` is not an identifier (letters, digits \
			 and `_` only, not starting with a digit)"
		));
	}

	Ok(super::Descriptor::Ability {
		Name: Name.to_string(),
		Flag: Compositional::Cfg::Capability::Capability_Flag::Fn(Name),
	})
}
