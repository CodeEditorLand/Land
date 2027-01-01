//! # Rail::Tests::Nested_Attribute_Reads_When_And_Unless: nested attributes
//!
//! ## Contract
//!
//! - `Nested_Attribute::Fn` MUST read `Rail::when` and `Rail::unless` bodies
//!   into `Guard` descriptors, ignore unrelated attributes and ignore the
//!   retired `Connective` alias.
//!
//! ## Limits
//!
//! - Three attribute shapes only.

#[test]
fn Fn() {
	let When: TokenStream2 = quote::quote! { Rail::when("Capability/Window") };

	let When_Guard =
		Nested_Attribute(&When).expect("when reads").expect("guard");

	assert_eq!(When_Guard.Negate, false);

	assert_eq!(When_Guard.Ability.Name, "Window");

	assert_eq!(When_Guard.Ability.Flag, "land_cap_window");

	let Unless: TokenStream2 =
		quote::quote! { Rail::unless("Capability/Window") };

	let Unless_Guard =
		Nested_Attribute(&Unless).expect("unless reads").expect("guard");

	assert_eq!(Unless_Guard.Negate, true);

	assert_eq!(Unless_Guard.Ability.Flag, "land_cap_window");

	let Retired: TokenStream2 =
		quote::quote! { Connective::unless("Capability/Window") };

	assert_eq!(Nested_Attribute(&Retired), Ok(None));

	let Other: TokenStream2 =
		quote::quote! { serde::thing("Capability/Window") };

	assert_eq!(Nested_Attribute(&Other), Ok(None));
}

use proc_macro2::TokenStream as TokenStream2;

use crate::Nested_Attribute::Fn as Nested_Attribute;
