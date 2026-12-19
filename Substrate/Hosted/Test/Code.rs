//! # Hosted::Test::Code: Rust source rendering, idents and const reading

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Code;

#[test]
fn Code_Renders_Ident_And_Reads_Const() {
	let Ident = Code::Ident("Hosted_Node");

	assert_eq!(Ident.to_string(), "Hosted_Node");

	let Rendered =
		Code::Render(quote::quote! { pub const A:&str = "a"; }, "// header");

	assert_eq!(Rendered, "// header\npub const A : & str = \"a\" ;\n");

	let Pretty =
		Code::Pretty(quote::quote! { pub const A:&str = "a"; }, "// header");

	assert_eq!(Pretty, "// header\npub const A: &str = \"a\";\n");

	assert_eq!(
		Code::Const("pub const TILE:&str = \"Hosted/A\";\n", "TILE").as_deref(),
		Some("Hosted/A")
	);

	assert_eq!(Code::Const("pub const N:usize = 1;\n", "N"), None);
}
