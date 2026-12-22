//! # Hosted::ExtHostRPC::Split: one surface split into shape and method
//!
//! ## Contract
//!
//! - `Fn(<Surface>) -> Option<(String, Option<String>)>`: splits an
//!   `ExtHostRPC/<Shape>` surface into `(Shape, None)` or an
//!   `ExtHostRPC/<Shape>/$<method>` surface into `(Shape, Some("$<method>"))`.
//! - Refuses a surface without the `ExtHostRPC/` prefix, an empty shape, an
//!   extra segment, or a method segment that does not start with `$` (or is
//!   only `$`) with `None` (mechanism: `Option`/early returns).
//!
//! ## Limits
//!
//! - Recognises only the exact `ExtHostRPC/` prefix and one optional
//!   `/$<method>` segment; it does not validate shape or method identifiers
//!   beyond that shape.
//! - A method containing `/` is refused rather than truncated.

/// Splits an `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
pub fn Fn(Surface:&str) -> Option<(String, Option<String>)> {

	let Rest = Surface.strip_prefix("ExtHostRPC/")?;

	let (Shape, Method) = match Rest.split_once('/') {
		Some((Shape, Method)) => {
			if !Method.starts_with('$')

				|| Method.len() < 2
				|| Method.contains('/')

			{
				return None;
			}

			(Shape, Some(Method.to_string()))
		},

		None => (Rest, None),
	};

	if Shape.is_empty() || Shape.contains('/') {
		return None;
	}

	Some((Shape.to_string(), Method))
}
