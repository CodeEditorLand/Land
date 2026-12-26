//! # Syntactic::Test::Summary::new_keeps_language_items_imports_and_bytes

#[test]
fn Fn() {

	let Items = vec![
		Summary::Item::Struct {
			Kind:String::from("struct"),

			Name:String::from("Beta"),
		},

		Summary::Item::Struct {
			Kind:String::from("fn"),

			Name:String::from("Epsilon"),
		},
	];

	let Imports = vec![String::from("std::fmt"), String::from("crate::a")];

	let One =
		Summary::Type::Struct::New("Rust", Items.clone(), Imports.clone(), 42);

	assert_eq!(One.Language, "Rust");

	assert_eq!(One.Items, Items);

	assert_eq!(One.Imports, Imports);

	assert_eq!(One.Bytes, 42);
}

use Syntactic::Summary;
