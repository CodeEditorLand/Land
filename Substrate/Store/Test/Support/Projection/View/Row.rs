//! # LibraryStore::Test::Support::Projection::View::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

use std::path::PathBuf;
use LibraryStore::Build::Migration;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;

pub fn Fn(ID:&str, Element:&str, Reads:&[&str], Output:&str) -> View::Type {
	View::Type {
		Anonymous:false,

		Derivation:"test".to_string(),

		Element:Element.to_string(),

		ID:ID.to_string(),

		Key:String::new(),

		Output:Output.to_string(),

		Reads:Reads.iter().map(|Each| Each.to_string()).collect(),
	}
}
