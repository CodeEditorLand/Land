//! # Rail::Tests::Nested_Attribute_Refuses_Non_Literal_And_Raw_Flag: refusals
//!
//! ## Contract
//!
//! - `Nested_Attribute::Fn` MUST refuse a non-literal path, a raw `land_cap_*`
//!   flag, and a path without `Capability/`.
//!
//! ## Limits
//!
//! - Three refusal shapes only.

#[test]
fn Fn() {
	let NonLiteral: TokenStream2 = quote::quote! { Rail::when(Window) };

	let Why = Nested_Attribute(&NonLiteral)
		.expect_err("a non-literal path is refused");

	assert!(Why.contains("expected"), "{Why}");

	let RawFlag: TokenStream2 = quote::quote! { Rail::when("land_cap_window") };

	assert!(
		Nested_Attribute(&RawFlag)
			.expect_err("a raw flag is refused")
			.contains("raw `land_cap_*` flag refused")
	);

	let BadPath: TokenStream2 = quote::quote! { Rail::when("Window") };

	assert_eq!(
		Nested_Attribute(&BadPath),
		Err(String::from("expected a `Capability/<Name>` path"))
	);

	let BadName: TokenStream2 =
		quote::quote! { Rail::when("Capability/Window Close") };

	assert!(
		Nested_Attribute(&BadName)
			.expect_err("a non-identifier capability name is refused")
			.contains("is not an identifier")
	);
}

use proc_macro2::TokenStream as TokenStream2;

use crate::Nested_Attribute::Fn as Nested_Attribute;
