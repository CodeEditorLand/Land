//! # Rail::Tests::Nested_Attribute_Reads_When_And_Unless: nested attributes
//!
//! ## Contract
//!
//! - `Nested_Attribute::Fn` MUST read `Rail::when` and `Connective::unless`
//!   bodies and ignore unrelated attributes.
//!
//! ## Limits
//!
//! - Three attribute shapes only.

#[test]
fn Fn() {

	let When:TokenStream2 = quote::quote! { Rail::when("Capability/Window") };

	assert_eq!(
		Nested_Attribute(&When),

		Ok(Some((false, String::from("land_cap_window"))))
	);

	let Unless:TokenStream2 =
		quote::quote! { Connective::unless("Capability/Window") };

	assert_eq!(
		Nested_Attribute(&Unless),

		Ok(Some((true, String::from("land_cap_window"))))
	);

	let Other:TokenStream2 =
		quote::quote! { serde::thing("Capability/Window") };

	assert_eq!(Nested_Attribute(&Other), Ok(None));
}

use proc_macro2::TokenStream as TokenStream2;

use crate::Nested_Attribute::Fn as Nested_Attribute;
