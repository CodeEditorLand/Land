//! # Factory::Test::Library::Local::Local_Loader_Finds_Named_Table: loader lookup
//!
//! ## Contract
//!
//! - `Factory::Local::Find::Fn` finds the `Source/Template.rs` `L!` block by
//!   macro name and returns its table.

#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("FactoryLocalProbe-{}", std::process::id()));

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

	assert_eq!(Table.Name.as_deref(), Some("V"));

	assert_eq!(Table.Shape.len(), 1);

	assert_eq!(Table.Shape[0].Name, "Twice");

	let _ = std::fs::remove_dir_all(&Root);
}

use Factory::Local::Find;
