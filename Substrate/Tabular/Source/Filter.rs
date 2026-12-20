//! # Tabular::Filter: row predicate expressions over JSON values
//!
//! ## Contract
//!
//! - `Allows` MUST evaluate a conjunction of `Field=Value` and `Field!=Value`
//!   terms; a malformed term MUST return `false`.
//! - `Field`/`Expected` MUST be non-empty; a missing field MUST fail the term.
//!
//! ## Limits
//!
//! - Pure JSON predicate evaluation; no store reads or family rows.

/// Whether a row passes a filter expression: a conjunction of `Field=Value`
/// and `Field!=Value` terms. A malformed term refuses the row (`false`).
pub fn Allows(Expr:&str, Row:&serde_json::Value) -> bool {

	for Term in Expr.split("&&") {
		let Term = Term.trim();

		if Term.is_empty() {
			return false;
		}

		let (Field, Expected, Equal) =
			if let Some((Field, Value)) = Term.split_once("!=") {
				(Field.trim(), Value.trim(), false)
			} else if let Some((Field, Value)) = Term.split_once('=') {
				(Field.trim(), Value.trim(), true)
			} else {
				return false;
			};

		if Field.is_empty() || Expected.is_empty() {
			return false;
		}

		let Actual = match Row.get(Field) {
			Some(serde_json::Value::String(Text)) => Text.clone(),

			Some(Other) => Other.to_string(),

			None => return false,
		};

		if (Actual == Expected) != Equal {
			return false;
		}
	}

	true
}
