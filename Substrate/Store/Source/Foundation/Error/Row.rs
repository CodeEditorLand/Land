//! # LibraryStore::Foundation::Error::Row: build one error row with the standard `cargo test -p Build` gate

pub(super) fn Fn(
	ID: &str,

	Boundary: &str,

	Kind: &str,

	Code: &str,

	When: &str,

	Recovery: &str,
) -> Type {
	Type {
		Boundary: String::from(Boundary),

		Code: String::from(Code),

		Gate: String::from("cargo test -p Build"),

		ID: String::from(ID),

		Kind: String::from(Kind),

		Recovery: String::from(Recovery),

		When: String::from(When),
	}
}

use super::*;
