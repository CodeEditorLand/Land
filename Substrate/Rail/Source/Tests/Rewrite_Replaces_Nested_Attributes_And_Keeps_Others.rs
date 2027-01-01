//! # Rail::Tests::Rewrite_Replaces_Nested_Attributes_And_Keeps_Others: rewrite
//!
//! ## Contract
//!
//! - `Rewrite::Fn` MUST replace nested `Rail::when` attributes with `#[cfg]`
//!   and keep other attributes.
//!
//! ## Limits
//!
//! - One nested attribute and one unrelated attribute only.

#[test]
fn Fn() {
	let Out = Rewrite({
		let Eliminated: TokenStream2 = quote::quote! {
			#[Rail::when("Capability/Window")]
			#[serde(rename = "x")]
			fn Sample() {}
		};

		Eliminated
	})
	.expect("rewrite succeeds");

	let Text = Out.to_string();

	assert!(Text.contains("# [cfg (land_cap_window)]"), "{Text}");

	assert!(Text.contains("# [serde (rename = \"x\")]"), "{Text}");

	assert!(!Text.contains("Rail :: when"), "{Text}");
}

use proc_macro2::TokenStream as TokenStream2;

use crate::Rewrite::Fn as Rewrite;
