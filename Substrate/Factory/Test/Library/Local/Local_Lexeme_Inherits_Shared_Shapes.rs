//! # Factory::Test::Library::Local::Local_Lexeme_Inherits_Shared_Shapes: inheritance
//!
//! ## Contract
//!
//! - A local lexeme inherits the shared shapes such as `Default` alongside its
//!   own `Twice`.

#[test]
fn Fn() {

	let Local = Factory::Local::Compile::Fn(
		r#"
use Lexeme::L;

L! {
	local V

	shape Twice(Value) = quote { (#Value) * 2 };
}
"#,
	)
	.expect("local lexemes");

	let Out = Expand::Entry::Fn(
		r#"fn f(Param:Option<u32>) {
	let _ = V!(Twice(2));
	let _ = V!(Param |> Default);
}
"#,
		&Local,

		"test.rs",
	)
	.expect("expansion");

	assert!(!Out.contains("V!("), "{Out}");

	assert!(Has(&Out, "(2) * 2"), "{Out}");

	assert!(Has(&Out, "(Param).unwrap_or_default()"), "{Out}");
}

use Factory::Expand;

use crate::Support::Has::Fn as Has;
