//! # LibraryStore::Projection::Filter::Allows: whether a row passes a filter expression: a conjunction of `Field=Value` and `Field!=Value` terms

/// Whether a row passes a filter expression: a conjunction of `Field=Value`
/// and `Field!=Value` terms. A malformed term refuses the row (`false`).
pub fn Fn(Expr: &str, Row: &serde_json::Value) -> bool {
	let Some(Map) = Row.as_object() else {
		return false;
	};

	for Term in Expr.split(',') {
		let Term = Term.trim();

		if Term.is_empty() {
			continue;
		}

		if let Some((Field, Expected)) = Term.split_once("!=") {
			let Actual =
				Map.get(Field.trim()).and_then(|V| V.as_str()).unwrap_or("");

			if Actual == Expected.trim() {
				return false;
			}
		} else if let Some((Field, Expected)) = Term.split_once('=') {
			let Actual =
				Map.get(Field.trim()).and_then(|V| V.as_str()).unwrap_or("");

			if Actual != Expected.trim() {
				return false;
			}
		} else {
			return false;
		}
	}

	true
}

use super::*;
