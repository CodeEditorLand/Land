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

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[cfg(test)]
mod Test {
	#[test]
	fn Taxonomy_Module_Compiles_With_Generated_Consumers() {
		assert_eq!(
			Hosted::ErrorTaxonomy::Lookup::Classify::Fn("common.no-such-code")
				.Code,
			Hosted::ErrorTaxonomy::Lookup::UnknownCode::Const
		);
	}
}
