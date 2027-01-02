//! # Tabular::Test::Select::Select_Filters_Then_Sorts_By_Projected_Key: select filters then sorts by projected key

#[test]
fn Fn() {
	assert_eq!(
		Select::Select::Fn(
			vec![
				Row("c", "keep"),
				Row("a", "drop"),
				Row("b", "keep"),
				Row("d", "keep"),
			],
			|Each| Each.1 == "keep",
			|Each| Each.0.clone()
		),
		vec![Row("b", "keep"), Row("c", "keep"), Row("d", "keep")]
	);
}

use Tabular::Query::{Select, Select::Sort_By::Fn as Sort_By};

use crate::Support::Row::Fn as Row;
