//! # Hosted::Boundary::Record: strict object check with allowed fields and unknown-field policy
//!
//! ## Contract
//!
//! - `Fn(Value, Path, Allowed, Limit)` requires a JSON object; a non-object
//!   returns `ErrorCode::InvalidType`.
//! - Forbidden keys from `Limit::ForbiddenKeys` are refused with
//!   `ErrorCode::ForbiddenKey`, even when listed in `Allowed`.
//! - With `Some(Allowed)`, keys outside the list follow `Limit::UnknownFields`:
//!   `Reject` returns `ErrorCode::UnknownField`, `Allow` keeps them. `None`
//!   allows every non-forbidden key.
//! - `Allowed` names are matched exactly; aliases remain the caller's mapping.
//!
//! ## Limits
//!
//! - Returns a borrow of the parsed object; it never clones or strips fields.
//! - Key count is checked against `Limit::MaxObjectKeys`; value types are the
//!   caller's generated DTO checks.

/// Validates one object and returns its fields for typed decoding.
pub fn Fn<'a>(
	Value:&'a serde_json::Value,

	Path:&str,

	Allowed:Option<&[&str]>,

	Limit:&super::Limit::BoundaryLimit,
) -> Result<
	&'a serde_json::Map<String, serde_json::Value>,

	super::Error::BoundaryError,

> {

	let Fields = Value.as_object().ok_or_else(|| {
		super::Error::BoundaryError::New(
			super::Error::ErrorCode::InvalidType,

			Path,

			"expected an object",
		)
	})?;

	if Fields.len() > Limit.MaxObjectKeys {
		return Err(super::Error::BoundaryError::New(
			super::Error::ErrorCode::SizeExceeded,

			Path,

			format!("object key count exceeds limit {}", Limit.MaxObjectKeys),
		));
	}

	let Forbidden:std::collections::BTreeSet<&str> =
		Limit.ForbiddenKeys.iter().map(String::as_str).collect();

	let AllowedSet:Option<std::collections::BTreeSet<&str>> =
		Allowed.map(|Items| Items.iter().copied().collect());

	for Key in Fields.keys() {
		let KeyPath = format!("{Path}.{Key}");

		if Forbidden.contains(Key.as_str()) {
			return Err(super::Error::BoundaryError::New(
				super::Error::ErrorCode::ForbiddenKey,

				KeyPath,

				format!("forbidden key \"{Key}\""),
			));
		}

		if let Some(AllowedSet) = &AllowedSet {
			if !AllowedSet.contains(Key.as_str())

				&& Limit.UnknownFields
					== super::Limit::UnknownFieldPolicy::Reject
			{
				return Err(super::Error::BoundaryError::New(
					super::Error::ErrorCode::UnknownField,

					KeyPath,

					"unknown field",
				));
			}
		}
	}

	Ok(Fields)
}
