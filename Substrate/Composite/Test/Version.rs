//! # Composite::Test::Version: version parsing, ordering and compatibility
//!
//! ## Contract
//!
//! - `Version::Parse` MUST accept canonical `major.minor[.patch]` text and MUST
//!   refuse empty, non-numeric, signed, whitespace, over-long and leading-zero
//!   forms.
//! - `Version::Text`/`Parse` MUST round-trip and keep the digest stable;
//!   `Check` MUST accept parsed values.
//! - Ordering MUST treat an absent patch as `0`, so `0.1 == 0.1.0`.
//! - `Compatible_With` MUST require the same major and a consumer minor no
//!   greater than the provider minor; an equal minor also requires the consumer
//!   patch to be no greater than the provider patch.
//!
//! ## Limits
//!
//! - Fixed examples only; no registry, feature negotiation or I/O.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

use Composite::Version::Version;

#[test]
fn Version_Text_Round_Trips() {
	for Text in ["0.1", "1.2", "0.1.0", "1.2.3", "10.20.30"] {
		let Each = Version::Parse(Text).expect("valid version parses");

		Each.Check().expect("parsed version checks");

		assert_eq!(Text, Each.Text(), "text is canonical");

		let Parsed = Version::Parse(&Each.Text()).expect("text parses back");

		assert_eq!(Each, Parsed, "value round-trips");

		assert_eq!(Each.Digest(), Parsed.Digest(), "digest is stable");

		assert_eq!(64, Each.Digest().len(), "digest is 64 hex chars");
	}

	let Built = Version::New(2, 4, Some(6));

	assert_eq!("2.4.6", Built.Text());

	assert_eq!(Built, Version::Parse("2.4.6").expect("parse"));

	assert_eq!("2.4", Version::New(2, 4, None).Text());
}

#[test]
fn Version_Parse_Refuses_Invalid_Text() {
	for Text in [
		"",
		"1",
		"0.",
		".1",
		"0.1.",
		"0.1.2.3",
		"0..1",
		"0.a",
		"a.0",
		"0.1-beta",
		"0.1+build",
		" 0.1",
		"0.1 ",
		"+0.1",
		"-0.1",
		"00.1",
		"0.01",
		"0.1.00",
		"4294967296.0",
		"0.4294967296",
		"0.1.4294967296",
	] {
		assert!(Version::Parse(Text).is_none(), "`{Text}` must be refused");
	}
}

#[test]
fn Version_Orders_By_Components() {
	let A = Version::Parse("0.1").expect("parse");

	let B = Version::Parse("0.1.0").expect("parse");

	let C = Version::Parse("0.1.1").expect("parse");

	let D = Version::Parse("0.2").expect("parse");

	let E = Version::Parse("1.0").expect("parse");

	assert_eq!(A, B, "absent patch equals zero");

	assert!(A < C);

	assert!(C < D);

	assert!(D < E);

	assert!(E > A);

	let mut Sorted = vec![E.clone(), C.clone(), A.clone(), D.clone()];

	Sorted.sort();

	assert_eq!(vec![A, C, D, E], Sorted);
}

#[test]
fn Version_Compatibility_Requires_Same_Major() {
	let Consumer = Version::Parse("0.1").expect("parse");

	assert!(Consumer.Compatible_With(&Version::Parse("0.1").expect("parse")));

	assert!(Consumer.Compatible_With(&Version::Parse("0.2").expect("parse")));

	assert!(!Consumer.Compatible_With(&Version::Parse("0.0").expect("parse")));

	assert!(!Consumer.Compatible_With(&Version::Parse("1.1").expect("parse")));
}

#[test]
fn Version_Compatibility_Checks_Patch_At_Equal_Minor() {
	let Consumer = Version::Parse("0.1.2").expect("parse");

	assert!(Consumer.Compatible_With(&Version::Parse("0.1.2").expect("parse")));

	assert!(Consumer.Compatible_With(&Version::Parse("0.1.3").expect("parse")));

	assert!(
		!Consumer.Compatible_With(&Version::Parse("0.1.1").expect("parse"))
	);

	assert!(
		Version::Parse("0.1")
			.expect("parse")
			.Compatible_With(&Version::Parse("0.1.0").expect("parse"))
	);

	assert!(
		!Version::Parse("0.1.1")
			.expect("parse")
			.Compatible_With(&Version::Parse("0.1").expect("parse"))
	);

	assert!(
		Version::Parse("0.1.9")
			.expect("parse")
			.Compatible_With(&Version::Parse("0.2.0").expect("parse"))
	);
}
