//! # Tabular::Query::Filter::Allows: Allows

/// Whether a row passes a filter expression: a conjunction of `Field=Value`
/// and `Field!=Value` terms. A malformed term refuses the row (`false`).
pub fn Fn(Expr:&str, Row:&serde_json::Value) -> bool {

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

		if ((match Row.get(Field) {
			Some(serde_json::Value::String(Text)) => Text.clone(),

			Some(Other) => Other.to_string(),

			None => return false,
		}) == Expected)

			!= Equal
		{
			return false;
		}
	}

	true
}
