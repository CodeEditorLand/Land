//! # Lexical::Test::a_fold_deeper_than_64_is_refused: a fold deeper than 64 is refused

#[test]
fn Fn() {
	let mut Source = Hosted::Text::Builder::TextBuilderRow::New();

	Source.Line("atom Key(Key) = quote { #Input.get(#Key) };");

	for Index in 0..80 {
		Source.Line(&format!("shape S{Index}(X) = X |> S{};", Index + 1));
	}

	Source.Line("shape S80(X) = X |> Key(\"k\");");

	let Source = Source.Finish();

	let Why = Fold(&Source, "S0").expect_err("refused");

	assert!(Why.contains("fold depth"), "{Why}");
}

use crate::{
	Lexeme::Render,
	Pipeline::Compile,
	Test::Support::Fold::Fn as Fold,
};
