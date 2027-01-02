//! # Tabular::Test::Select::Select_Ignores_Original_Order_For_Distinct_Keys: select ignores original order for distinct keys

#[test]
fn Fn() {
	let Two = vec![Row("c", "keep"), Row("b", "keep"), Row("a", "keep")];

	let First = Select::Select::Fn(
		vec![Row("b", "keep"), Row("a", "keep"), Row("c", "keep")],
		|_| true,
		|Each| Each.0.clone(),
	);

	assert_eq!(First, Select::Select::Fn(Two, |_| true, |Each| Each.0.clone()));

	assert_eq!(
		First,
		vec![Row("a", "keep"), Row("b", "keep"), Row("c", "keep")]
	);
}

use Tabular::Query::{Select, Select::Sort_By::Fn as Sort_By};

use crate::Support::Row::Fn as Row;
