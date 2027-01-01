//! # Lexeme::Test::Table::Every_Shape_Has_A_Stable_Number: stable shape numbers
//!
//! ## Contract
//!
//! - The compiled table's shape IDs are exactly `1..=len`.

#[test]
fn Fn() {

	let Table = Compile::Fn::Fn().expect("the shared lexicon compiles");

	let mut ID_List:Vec<u16> =
		Table.Body.Shape.iter().map(|Each| Each.ID).collect();

	ID_List.sort();

	assert_eq!(
		ID_List,

		(1..=Table.Body.Shape.len() as u16).collect::<Vec<u16>>()
	);
}

use crate::Compile;
