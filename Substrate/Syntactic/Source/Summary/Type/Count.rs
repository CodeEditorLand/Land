//! # Syntactic::Summary::Type::Count: Count

/// Counts how many declarations of one kind the summary row carries.
pub fn Fn(Summary:&super::SyntacticSummaryRow, Kind:&str) -> usize {

	Summary
		.Body
		.Items
		.iter()
		.filter(|Each| Each.Body.Kind == Kind)
		.count()
}
