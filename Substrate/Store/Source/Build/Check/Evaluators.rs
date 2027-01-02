//! # LibraryStore::Build::Check::Evaluators: the declared check ids that have a source evaluator, derived where the id literal appears twice or more

pub fn Fn() -> Vec<String> {
	// Derived from the source, not a second hand-kept list: a declared check id
	// has an evaluator when its literal appears more than once across
	// `Check.rs` and the `Check::Run` leaves - the declaration row and the
	// evaluator that pushes its diagnostic.
	let Source: &str = crate::Build::Check::Run::Sources::Const;

	Defaults()
		.into_iter()
		.map(|Each| Each.ID)
		.filter(|ID| Source.matches(&format!("\"{ID}\"")).count() >= 2)
		.collect()
}

use super::*;
