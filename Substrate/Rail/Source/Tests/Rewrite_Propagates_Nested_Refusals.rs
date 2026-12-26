//! # Rail::Tests::Rewrite_Propagates_Nested_Refusals: refusal propagation
//!
//! ## Contract
//!
//! - `Rewrite::Fn` MUST propagate a nested raw-flag refusal.
//!
//! ## Limits
//!
//! - One nested refusal only.

#[test]
fn Fn() {

	let Why = Rewrite({
		let Eliminated:TokenStream2 = quote::quote! {
			#[Rail::unless("land_cap_window")]
			fn Sample() {}
		};

		Eliminated
	})
	.expect_err("a raw nested flag is refused");

	assert!(Why.contains("raw `land_cap_*` flag refused"), "{Why}");
}

use proc_macro2::TokenStream as TokenStream2;

use crate::Rewrite::Fn as Rewrite;
