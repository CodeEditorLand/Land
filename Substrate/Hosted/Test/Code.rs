//! # Hosted::Test::Code: Rust source rendering, idents and const reading
//!
//! ## Contract
//!
//! - `Code::Ident::Fn(<Name>)` MUST produce an identifier whose `to_string()`
//!   is `<Name>`.
//! - `Code::Render::Fn(<Tokens>, <Header>)` MUST join the header and the token
//!   stream with a newline.
//! - `Code::Pretty::Fn(<Tokens>, <Header>)` MUST parse and format the tokens so
//!   the output contains the header and the formatted item.
//! - `Code::Const::Fn(<Text>, <Name>)` MUST return `Some(<Value>)` for a
//!   top-level string const and `None` for a non-string const or absent name
//!   (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Exercises one const and one token stream; it does not cover `Env_Key` or
//!   `Env_Keys`.
//! - The rendered text assertion depends on `prettyplease` output spacing.
//!
//! Because: this is the smoke test for the source-rendering helpers other
//! generators rely on.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Code;

#[test]
fn Code_Renders_Ident_And_Reads_Const() {
	let Ident = Code::Ident::Fn("Hosted_Node");

	assert_eq!(Ident.to_string(), "Hosted_Node");

	let Rendered = Code::Render::Fn(
		quote::quote! { pub const A:&str = "a"; },
		"// header",
	);

	assert_eq!(Rendered, "// header\npub const A : & str = \"a\" ;\n");

	let Pretty = Code::Pretty::Fn(
		quote::quote! { pub const A:&str = "a"; },
		"// header",
	);

	assert_eq!(Pretty, "// header\npub const A: &str = \"a\";\n");

	assert_eq!(
		Code::Const::Fn("pub const TILE:&str = \"Hosted/A\";\n", "TILE")
			.as_deref(),
		Some("Hosted/A")
	);

	assert_eq!(Code::Const::Fn("pub const N:usize = 1;\n", "N"), None);
}
