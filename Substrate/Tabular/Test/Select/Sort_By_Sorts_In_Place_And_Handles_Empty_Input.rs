//! # Tabular::Test::Select::Sort_By_Sorts_In_Place_And_Handles_Empty_Input: sort by sorts in place and handles empty input

#[test]
fn Fn() {
	let mut Rows = vec![Row("b", "x"), Row("c", "x"), Row("a", "x")];

	Sort_By(&mut Rows, |Each| Each.0.clone());

	assert_eq!(Rows, vec![Row("a", "x"), Row("b", "x"), Row("c", "x")]);

	let mut Empty: Vec<(String, String)> = Vec::new();

	Sort_By(&mut Empty, |Each| Each.0.clone());

	assert!(Empty.is_empty());

	let mut One = vec![Row("only", "x")];

	Sort_By(&mut One, |Each| Each.0.clone());

	assert_eq!(One, vec![Row("only", "x")]);
}

use Tabular::Query::{Select, Select::Sort_By::Fn as Sort_By};

use crate::Support::Row::Fn as Row;
