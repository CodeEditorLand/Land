//! # Factory::Test::Library::Local::Local_Loader_Finds_Named_Table: loader lookup
//!
//! ## Contract
//!
//! - `Factory::Local::Find::Fn` finds the `Source/Template.rs` `L!` block by
//!   macro name and returns its table.

#[test]
fn Fn() {

	let Root = TestSupport::Scratch::Dir::Fn("FactoryLocalProbe", "");

	let Source = Root.join("Source/Template.rs");

	std::fs::create_dir_all(Source.parent().expect("parent")).expect("dir");

	std::fs::write(
		&Source,

		r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}"#,
	)
	.expect("template");

	let Table = Find::Fn(&Root, "V").expect("local table");

	assert_eq!(Table.Body.Name.as_deref(), Some("V"));

	assert_eq!(Table.Body.Shape.len(), 1);

	assert_eq!(Table.Body.Shape[0].Name, "Twice");

	TestSupport::Scratch::Clean::Fn(&Root);
}

use Factory::Local::Find;
