//! # LibraryStore::Test::Support::Projection::Column::Member: Member fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Member` fixture.

pub fn Fn(Name:&str, Kind:&str, Signature:&str) -> Schema::Member {
	Schema::Member {
		Kind:Kind.to_string(),

		Name:Name.to_string(),

		Signature:Signature.to_string(),
	}
}

use std::path::PathBuf;
use LibraryStore::Projection::Column;
use LibraryStore::Contract::Schema;
use crate::Support::Shared::Scratch::Fn as Scratch;
