//! # Factory::Test::Expand::Entry::Expand_Prunes_Lexeme_Items_And_Skips_L_Blocks: pruning and remainder checks
//!
//! ## Contract
//!
//! - `Factory::Expand::Entry::Fn` prunes `use Lexeme::L;` imports and `L!`
//!   blocks even when the source carries no lexeme call.
//! - A lexeme call written inside an inline `L!` block is a declaration
//!   template, not a remaining call: expansion settles instead of refusing.

#[test]
fn Fn() {

	// A file with only a lexeme import and an L! block is pruned even though
	// it carries no lexeme call.
	let Pruned = Factory::Expand::Entry::Fn(
		"use Lexeme::L;\nL! { local V }\n",

		&[],

		"Template.rs",
	)
	.expect("lexeme items prune");

	assert!(!Pruned.contains("Lexeme::L"), "{Pruned}");

	assert!(!Pruned.contains("L!"), "{Pruned}");

	// The import and the block are pruned alongside call expansion, while an
	// ordinary local re-export stays.
	let Mixed = Factory::Expand::Entry::Fn(
		"use Lexeme::L;\nL! { local V }\npub(crate) use V;\nfn f() -> i32 { T!(Or(None, 3)) }\n",

		&[],

		"probe.rs",
	)
	.expect("mixed source expands");

	assert!(!Mixed.contains("Lexeme::L"), "{Mixed}");

	assert!(!Mixed.contains("L!"), "{Mixed}");

	assert!(Has(&Mixed, "pub(crate) use V"), "{Mixed}");

	assert!(Has(&Mixed, "(None).unwrap_or(3)"), "{Mixed}");

	// An inline L! block whose template names a lexeme is a declaration, not
	// a remaining call.
	let Local = Factory::Local::Compile::Fn(
		r#"use Lexeme::L;
L! {
	local V
	shape Twice(Value) = quote { (#Value) * 2 };
}"#,
	)
	.expect("local lexemes");

	let Nested = Factory::Expand::Entry::Fn(
		r#"use Lexeme::L;
L! {
	local V
	shape Inner(Value) = quote { V!(Twice(#Value)) };
}
fn f() -> i32 { V!(Twice(3)) }
"#,
		&Local,

		"nested.rs",
	)
	.expect("a declaration inside L! is not a remaining call");

	assert!(!Nested.contains("V!("), "{Nested}");

	assert!(!Nested.contains("L!"), "{Nested}");

	assert!(!Nested.contains("Lexeme::L"), "{Nested}");

	assert!(Has(&Nested, "(3) * 2"), "{Nested}");
}

use crate::Support::Has::Fn as Has;
