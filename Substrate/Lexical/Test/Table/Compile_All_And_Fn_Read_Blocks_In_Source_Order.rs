//! # Lexical::Test::Table::Compile_All_And_Fn_Read_Blocks_In_Source_Order: compile all and fn read blocks in source order

#[test]
fn Fn() {
	let Source = r#"
		fn Nested() {
			L! { atom First() = quote { first }; }
		}
		L! { atom Second() = quote { second }; shape S(X) = quote { #X }; }
	"#;

	let All = Compile::All::Fn(Source).expect("both blocks compile");

	assert_eq!(All.len(), 2);

	assert_eq!(All[0].Body.Atom[0].Name, "First");

	assert_eq!(All[1].Body.Atom[0].Name, "Second");

	assert_eq!(All[1].Body.Shape[0].Name, "S");

	assert_eq!(
		Compile::Fn::Fn(Source).expect("first block").Body.Atom[0].Name,
		"First"
	);

	assert!(
		Compile::All::Fn("fn Nothing() {}")
			.expect("no blocks is fine")
			.is_empty()
	);

	let Why = Compile::Fn::Fn("fn Nothing() {}").expect_err("must refuse");

	assert!(Why.contains("no `L! { ... }` block found"), "{Why}");

	let Lex = Compile::All::Fn("L! { \"").expect_err("must refuse");

	assert!(Lex.contains("lex error"), "{Lex}");

	assert!(
		!Compile::All::Fn("L! { not a declaration }")
			.expect_err("must refuse")
			.is_empty()
	);
}

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::{
	CompileSource::Fn as Compile_Source,
	Pieces::Fn as Pieces,
};
