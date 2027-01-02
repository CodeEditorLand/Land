//! # Lexical::Test::a_then_pipe_folds_like_the_bar_pipe: a then pipe folds like the bar pipe

#[test]
fn Fn() {
	let Source = r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
		atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
		shape Bar(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
		shape Then_(Value, Key, Fallback) = Value Then Key(Key) Then Texted Then Or(Fallback);
	"#;

	assert_eq!(
		Fold(Source, "Bar").expect("bar folds"),
		Fold(Source, "Then_").expect("then folds")
	);
}

use crate::{
	Lexeme::Render,
	Pipeline::Compile,
	Test::Support::Fold::Fn as Fold,
};
