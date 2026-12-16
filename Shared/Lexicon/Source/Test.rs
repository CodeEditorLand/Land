//! # Test: the definition compiler's own suite
//!
//! ## What this is
//!
//! Four checks over the fold: a shape folds into another shape, `Then` folds
//! like `|>`, a cycle is refused with its path, and a fold deeper than 64 is
//! refused.
//!
//! ## Why it exists
//!
//! Recursion is the one part of the definition compiler that can fail on a
//! valid-looking block. These tests pin the fold's equality and both refusals
//! without invoking the proc macro from its own crate.
//!
//! ## What it refuses
//!
//! Nothing: this file only asserts what `Folder::Fold` must answer.

use crate::Block::Block;
use crate::Folder::Folder;
use crate::Split::Fn as Split;
use proc_macro2::TokenStream as Stream;

/// Fold one named shape from a block written as source.
fn Fold(Source:&str, Name:&str) -> Result<Stream, String> {
	let Parsed = syn::parse_str::<Block>(Source).expect("parses");

	let (Atom, Shape) = Split(&Parsed.Entry);

	let Folder = Folder { Atom:&Atom, Shape:&Shape };

	let Some(Found) =
		Shape.iter().copied().find(|Each| Each.Name.to_string() == Name)
	else {
		panic!("no shape `{Name}`");
	};

	Folder.Fold(Found)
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

	assert_eq!(Flat.to_string(), Folded.to_string());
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

	assert_eq!(Bar.to_string(), Then_.to_string());
}

#[test]
fn a_cycle_is_refused_by_path() {
	let Source = r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape A(X) = X |> B;
		shape B(X) = X |> A;
	"#;

	let Why = Fold(Source, "A").expect_err("refused");

	assert!(Why.contains("folds into itself"), "{Why}");

	assert!(Why.contains("A -> B -> A"), "{Why}");
}

#[test]
fn a_fold_deeper_than_64_is_refused() {
	let mut Source =
		String::from("atom Key(Key) = quote { #Input.get(#Key) };\n");

	for Index in 0..80 {
		Source.push_str(&format!(
			"shape S{Index}(X) = X |> S{};\n",
			Index + 1
		));
	}

	Source.push_str("shape S80(X) = X |> Key(\"k\");\n");

	let Why = Fold(&Source, "S0").expect_err("refused");

	assert!(Why.contains("fold depth"), "{Why}");
}
