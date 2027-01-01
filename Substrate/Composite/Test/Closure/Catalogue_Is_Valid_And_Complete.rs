//! # Composite::Test::Closure::Catalogue_Is_Valid_And_Complete: catalogue algebra contract
//!
//! ## Contract
//!
//! - `Catalogue::Validate::Fn()` MUST accept the catalogue shape.
//! - Every address from `Lookup::All_Addresses::Fn()` MUST be addressable, MUST
//!   resolve to the Division and Operation that built it, and MUST rebuild
//!   identically through `Lookup::Address::Fn`.
//! - `Lookup::Resolve::Fn` and `Lookup::Has::Fn` MUST refuse malformed and
//!   unknown addresses (absence law: no silent fallback).
//!
//! ## Limits
//!
//! - Pure catalogue algebra; no count pin and no filesystem input.

#[test]
fn Fn() {

	assert_eq!(Catalogue::Validate::Fn(), Ok(()));

	let Addresses = Catalogue::Lookup::All_Addresses::Fn();

	assert!(
		!Addresses.is_empty(),

		"catalogue must declare at least one address"
	);

	for Address in &Addresses {
		assert!(
			Catalogue::Lookup::Has::Fn(Address),

			"declared address {Address} must be addressable"
		);

		let (Division, Operation) = Catalogue::Lookup::Resolve::Fn(Address)
			.unwrap_or_else(|| panic!("declared address {Address} must resolve"));

		assert_eq!(
			Catalogue::Lookup::Address::Fn(Division, Operation).as_deref(),

			Some(Address.as_str())
		);
	}

	for Malformed in [
		"",

		"/",

		"Survey/",

		"/Count",

		"Survey/Unknown",

		"Survey/Count/Extra",
	] {
		assert!(
			Catalogue::Lookup::Resolve::Fn(Malformed).is_none(),

			"malformed address {Malformed:?} must be refused"
		);

		assert!(!Catalogue::Lookup::Has::Fn(Malformed));
	}
}

use Composite::Vocabulary::Catalogue;
