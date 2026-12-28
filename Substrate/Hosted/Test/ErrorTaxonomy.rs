//! # Hosted::Test::ErrorTaxonomy: taxonomy ownership, wire mappings and boundary-helper tests
//!
//! ## Contract
//!
//! - Runs the unit tests owned by `Hosted::ErrorTaxonomy` through the crate's
//!   registered `ErrorTaxonomy` test target, so `cargo test -p Hosted`
//!   exercises uniqueness, unknown-code handling, wire mappings and the
//!   boundary helpers.
//!
//! ## Limits
//!
//! - Delegates to the module's own `#[cfg(test)]` tests; adds no second copy.

#[cfg(test)]
mod Test {
	#[test]
	fn Taxonomy_Module_Compiles_With_Generated_Consumers() {
		assert_eq!(
			Hosted::ErrorTaxonomy::Classify("common.no-such-code").Code,

			Hosted::ErrorTaxonomy::UNKNOWN_CODE
		);
	}
}
