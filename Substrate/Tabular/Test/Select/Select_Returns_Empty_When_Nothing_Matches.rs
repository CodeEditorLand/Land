//! # Tabular::Test::Select::Select_Returns_Empty_When_Nothing_Matches: select returns empty when nothing matches

#[test]
fn Fn() {
	assert!(
		Select::Select::Fn(
			vec![Row("a", "drop")],
			|_| false,
			|Each| Each.0.clone(),
		)
		.is_empty()
	);
}

use Tabular::Query::{Select, Select::Sort_By::Fn as Sort_By};

use crate::Support::Row::Fn as Row;
