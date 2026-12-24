//! # LibraryStore::Test::Support::Projection::Index::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(Name:&str, Primary:bool, Unique:bool) -> Column::Type {
	Column::Type {
		AutoInc:false,

		Default:String::new(),

		Name:Name.to_string(),

		Position:0,

		Primary,

		Table:"Position".to_string(),

		Type:"number".to_string(),

		Unique,
	}
}

use std::path::PathBuf;
use LibraryStore::Projection::Column;
use LibraryStore::Projection::Index;
use crate::Support::Shared::Scratch::Fn as Scratch;
