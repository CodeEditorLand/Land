//! # Syntactic::Test::Summary::new_keeps_language_items_imports_and_bytes: new keeps language items imports and bytes

#[test]
fn Fn() {
	let Items = vec![
		Summary::Item::New(String::from("struct"), String::from("Beta")),
		Summary::Item::New(String::from("fn"), String::from("Epsilon")),
	];

	let Imports = vec![String::from("std::fmt"), String::from("crate::a")];

	let One =
		Summary::Type::New::Fn("Rust", Items.clone(), Imports.clone(), 42);

	assert_eq!(One.Body.Language, "Rust");

	assert_eq!(One.Body.Items, Items);

	assert_eq!(One.Body.Imports, Imports);

	assert_eq!(One.Body.Bytes, 42);

	assert_eq!(One.Origin.Generator, "Syntactic::Summary");

	assert!(One.Validate().is_ok());
}

use Syntactic::Summary;
