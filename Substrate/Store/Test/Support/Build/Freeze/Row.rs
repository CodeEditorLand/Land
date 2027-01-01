//! # LibraryStore::Test::Support::Build::Freeze::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(
	Variant: &str,

	Kind: &str,

	Target: &str,

	Key: &str,

	Value: &str,
) -> Freeze::Type {
	let mut Each = Freeze::Type {
		Derivation: "platform.ts".to_string(),

		Digest: String::new(),

		ID: format!("{Variant}/{Kind}/{Target}/{Key}"),

		Key: Key.to_string(),

		Kind: Kind.to_string(),

		Target: Target.to_string(),

		Value: Value.to_string(),

		Variant: Variant.to_string(),
	};

	Each.Digest = Freeze::Digest_For::Fn(&Each);

	Each
}

use std::path::PathBuf;

use LibraryStore::Build::{Freeze, Lock};

use crate::Support::Shared::{
	Fixture::SharedFixture as Fixture,
	Scratch::Fn as Scratch,
};
