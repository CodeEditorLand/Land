//! # Hosted::Boundary::Check: iterative validation of parsed JSON values and JSON text size
//!
//! ## Contract
//!
//! - `Fn(Value, Limit) -> Result<(), BoundaryError>` walks a parsed value
//!   iteratively and refuses depth, node count, string/array/object size,
//!   non-finite numbers and forbidden keys with typed errors.
//! - `Text(Text, Limit) -> Result<(), BoundaryError>` refuses JSON text whose
//!   UTF-8 byte length exceeds `MaxBytes` (`ErrorCode::SizeExceeded`).
//! - The root value has depth 0; each child adds one; depth above `MaxDepth` is
//!   refused.
//! - `MUST` never panic on any value or limit.
//!
//! ## Limits
//!
//! - `serde_json::Value` numbers are finite by construction; the finite check
//!   covers `Number::as_f64()` returning `None` or a non-finite value.
//! - The walk allocates one path string per pending value; it does not use
//!   recursion.

/// Validates one parsed JSON value against `Limit`.
pub fn Fn(
	Value:&serde_json::Value,

	Limit:&super::Limit::BoundaryLimit,
) -> Result<(), super::Error::BoundaryError> {

	let Forbidden:BBTreeSet<&str> =
		Limit.ForbiddenKeys.iter().map(String::as_str).collect();

	let mut Pending:Vec<(&serde_json::Value, String, usize)> =
		vec![(Value, "$".to_string(), 0)];

	let mut Nodes = 0usize;

	while let Some((Current, Path, Depth)) = Pending.pop() {
		if Depth > Limit.MaxDepth {
			return Err(super::Error::BoundaryError::New(
				super::Error::ErrorCode::DepthExceeded,

				Path,

				format!("JSON depth exceeds limit {}", Limit.MaxDepth),
			));
		}

		Nodes += 1;

		if Nodes > Limit.MaxNodes {
			return Err(super::Error::BoundaryError::New(
				super::Error::ErrorCode::NodeCountExceeded,

				Path,

				format!("JSON node count exceeds limit {}", Limit.MaxNodes),
			));
		}

		match Current {
			serde_json::Value::Null | serde_json::Value::Bool(_) => {},

			serde_json::Value::Number(Number) => {
				if Number.as_f64().map_or(true, |Item| !Item.is_finite()) {
					return Err(super::Error::BoundaryError::New(
						super::Error::ErrorCode::InvalidType,

						Path,

						"expected a finite JSON number",
					));
				}
			},

			serde_json::Value::String(Text) => {
				if Text.len() > Limit.MaxStringLength {
					return Err(super::Error::BoundaryError::New(
						super::Error::ErrorCode::SizeExceeded,

						Path,

						format!(
							"string length exceeds limit {}",

							Limit.MaxStringLength
						),
					));
				}
			},

			serde_json::Value::Array(Items) => {
				if Items.len() > Limit.MaxArrayLength {
					return Err(super::Error::BoundaryError::New(
						super::Error::ErrorCode::SizeExceeded,

						Path,

						format!(
							"array length exceeds limit {}",

							Limit.MaxArrayLength
						),
					));
				}

				for (Index, Item) in Items.iter().enumerate() {
					Pending.push((Item, format!("{Path}[{Index}]"), Depth + 1));
				}
			},

			serde_json::Value::Object(Fields) => {
				if Fields.len() > Limit.MaxObjectKeys {
					return Err(super::Error::BoundaryError::New(
						super::Error::ErrorCode::SizeExceeded,

						Path,

						format!(
							"object key count exceeds limit {}",

							Limit.MaxObjectKeys
						),
					));
				}

				for (Key, Item) in Fields {
					let KeyPath = format!("{Path}.{Key}");

					if Forbidden.contains(Key.as_str()) {
						return Err(super::Error::BoundaryError::New(
							super::Error::ErrorCode::ForbiddenKey,

							KeyPath,

							format!("forbidden key \"{Key}\""),
						));
					}

					if Key.len() > Limit.MaxStringLength {
						return Err(super::Error::BoundaryError::New(
							super::Error::ErrorCode::SizeExceeded,

							KeyPath,

							format!(
								"key length exceeds limit {}",

								Limit.MaxStringLength
							),
						));
					}

					Pending.push((Item, KeyPath, Depth + 1));
				}
			},
		}
	}

	Ok(())
}

/// Validates only the UTF-8 byte size of JSON text against `Limit::MaxBytes`.
pub fn Text(
	Text:&str,

	Limit:&super::Limit::BoundaryLimit,
) -> Result<(), super::Error::BoundaryError> {

	if Text.len() > Limit.MaxBytes {
		return Err(super::Error::BoundaryError::New(
			super::Error::ErrorCode::SizeExceeded,

			"$",

			format!(
				"JSON text is {} bytes, exceeds limit {}",

				Text.len(),

				Limit.MaxBytes
			),
		));
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;
