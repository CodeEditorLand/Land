//! # Lexical::Test::Table::Table_Builds_Atom_Shape_Rows_And_Reference: table builds atom shape rows and reference

#[test]
fn Fn() {
	let Table = Compile_Source(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape Plain(X) = quote { #X };
		shape Piped(X) = X |> Key("k");
	"#,
	);

	assert!(!Table.Body.Local);

	assert_eq!(Table.Body.Name, None);

	assert_eq!(Table.Body.Atom.len(), 1);

	assert_eq!(Table.Body.Atom[0].Name, "Key");

	assert_eq!(Table.Body.Atom[0].Parameter, vec![String::from("Key")]);

	assert_eq!(
		Render::Text::Fn(&Table.Body.Atom[0].Template),
		"#Input.get(#Key)"
	);

	assert_eq!(Table.Body.Shape.len(), 2);

	assert_eq!(Table.Body.Shape[0].ID, 1);

	assert_eq!(Table.Body.Shape[0].Name, "Plain");

	assert_eq!(Table.Body.Shape[0].Composition, "template");

	assert_eq!(Render::Text::Fn(&Table.Body.Shape[0].Template), "#X");

	assert_eq!(Table.Body.Shape[1].ID, 2);

	assert_eq!(Table.Body.Shape[1].Name, "Piped");

	assert_eq!(Table.Body.Shape[1].Composition, "X |> Key(\"k\")");

	assert_eq!(
		Render::Text::Fn(&Table.Body.Shape[1].Template),
		"(#X).get(\"k\")"
	);

	let Reference = Lexical::Pipeline::Table::Reference::Fn(&Table);

	assert!(Reference.contains("`Plain`"), "{Reference}");

	assert!(Reference.contains("`Piped`"), "{Reference}");

	assert!(Reference.contains("template"), "{Reference}");

	assert!(Reference.contains("X |> Key(\"k\")"), "{Reference}");

	assert!(Reference.contains("Atom: Key(Key)"), "{Reference}");

	assert!(Reference.contains("Examples:"), "{Reference}");

	assert!(Reference.contains("- `T!(Plain(X))`"), "{Reference}");

	let Neutral = Lexical::Pipeline::Table::Neutral::Fn(&Table);

	assert_eq!(Neutral.Body.Shape.len(), 2);

	assert_eq!(
		Render::Text::Fn(&Neutral.Body.Shape[1].Template),
		"(#X).get(\"k\")"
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
