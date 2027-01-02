//! # Lexical::Test::a_shape_folds_into_a_shape: a shape folds into a shape

#[test]
fn Fn() {
	let Source = r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
		atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
		atom Genic = quote { #Input.to_string() };
		shape Texted(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
		shape Flat(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback) |> Genic;
		shape Folded(Value, Key, Fallback) = Value |> Texted(Key, Fallback) |> Genic;
	"#;

	assert_eq!(
		Fold(Source, "Flat").expect("flat folds"),
		Fold(Source, "Folded").expect("folded folds")
	);
}

use crate::{
	Lexeme::Render,
	Pipeline::Compile,
	Test::Support::Fold::Fn as Fold,
};
