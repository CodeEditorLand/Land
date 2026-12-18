#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Kernel::Refusal::{Kind, Refusal};

#[test]
fn kind_names_are_stable_lowercase() {
	assert_eq!(Kind::Missing.Name(), "missing");

	assert_eq!(Kind::Invalid.Name(), "invalid");

	assert_eq!(Kind::Conflict.Name(), "conflict");

	assert_eq!(Kind::Unsupported.Name(), "unsupported");
}

#[test]
fn text_renders_kind_colon_detail() {
	let One = Refusal::New(Kind::Missing, "store absent");

	assert_eq!(One.Text(), "missing: store absent");
}

#[test]
fn empty_detail_is_reported() {
	let One = Refusal::New(Kind::Invalid, "");

	assert!(One.Is_Empty());

	assert_eq!(One.Text(), "invalid: ");
}

#[test]
fn new_keeps_kind_and_detail() {
	let One = Refusal::New(Kind::Conflict, "two writers");

	assert_eq!(One.Kind, Kind::Conflict);

	assert_eq!(One.Detail, "two writers");

	assert!(!One.Is_Empty());
}
