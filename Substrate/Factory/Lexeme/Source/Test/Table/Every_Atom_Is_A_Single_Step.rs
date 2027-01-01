//! # Lexeme::Test::Table::Every_Atom_Is_A_Single_Step: unique atoms
//!
//! ## Contract
//!
//! - The compiled table contains `Key`, `Texted`, `Genic`, `Ok` and `Context`
//!   and every atom name is unique.

#[test]
fn Fn() {

	let Table = Compile::Fn::Fn().expect("the shared lexicon compiles");

	let Name:Vec<&str> =
		Table.Body.Atom.iter().map(|Each| Each.Name.as_str()).collect();

	assert!(Name.contains(&"Key"));

	assert!(Name.contains(&"Texted"));

	assert!(Name.contains(&"Genic"));

	assert!(Name.contains(&"Ok"));

	assert!(Name.contains(&"Context"));

	assert_eq!(
		Name.len(),

		Name.iter().collect::<bbtree::unsync::BBTreeSet<_>>().len()
	);
}

use crate::Compile;
