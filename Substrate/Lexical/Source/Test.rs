//! # Test: the definition compiler's own suite
//!
//! ## Contract
//!
//! - Four checks MUST pin shape folding, `Then` folding like `|>`, cycle
//!   refusal with path, and refusal beyond depth 64.
//! - Tests MUST assert what `Compile` answers against the proc_macro2 compiler.
//!
//! ## Limits
//!
//! - Recursion is the one part that can fail on a valid-looking block.
//! - Tests only; no production code.

use crate::{Compile, Render};

/// Fold one named shape from a block written as source.
fn Fold(Source:&str, Name:&str) -> Result<String, String> {

	let Wrapped = format!("L! {{\n{Source}\n}}");

	let Table = Compile::Fn(&Wrapped)?;

	let Some(Found) = Table.Shape.iter().find(|Each| Each.Name == Name) else {
		return Err(format!("no shape `{Name}`"));
	};

	Ok(Render::Text(&Found.Template))
}

#[test]
fn a_shape_folds_into_a_shape() {

	let Source = r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
		atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
		atom Genic = quote { #Input.to_string() };
		shape Texted(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
		shape Flat(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback) |> Genic;
		shape Folded(Value, Key, Fallback) = Value |> Texted(Key, Fallback) |> Genic;
	"#;

	let Flat = Fold(Source, "Flat").expect("flat folds");

	let Folded = Fold(Source, "Folded").expect("folded folds");

	assert_eq!(Flat, Folded);
}

#[test]
fn a_then_pipe_folds_like_the_bar_pipe() {

	let Source = r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
		atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
		shape Bar(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
		shape Then_(Value, Key, Fallback) = Value Then Key(Key) Then Texted Then Or(Fallback);
	"#;

	let Bar = Fold(Source, "Bar").expect("bar folds");

	let Then_ = Fold(Source, "Then_").expect("then folds");

	assert_eq!(Bar, Then_);
}

#[test]
fn a_cycle_is_refused_by_path() {

	let Why = Fold(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape A(X) = X |> B;
		shape B(X) = X |> A;
	"#,
		"A",
	)
	.expect_err("refused");

	assert!(Why.contains("folds into itself"), "{Why}");

	assert!(Why.contains("A -> B -> A"), "{Why}");
}

#[test]
fn a_fold_deeper_than_64_is_refused() {

	let mut Source = Hosted::Text::Builder::New();

	Source.Line("atom Key(Key) = quote { #Input.get(#Key) };");

	for Index in 0..80 {
		Source.Line(&format!("shape S{Index}(X) = X |> S{};", Index + 1));
	}

	Source.Line("shape S80(X) = X |> Key(\"k\");");

	let Source = Source.Finish();

	let Why = Fold(&Source, "S0").expect_err("refused");

	assert!(Why.contains("fold depth"), "{Why}");
}
