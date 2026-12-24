//! # LibraryStore::Test::Support::Projection::Rule::Rule_Row: Rule Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Rule_Row` fixture.

use std::path::Path;
use LibraryStore::Projection::Probe;
use LibraryStore::Projection::Rule;
use crate::Support::Shared::Scratch::Fn as Scratch;

pub fn Fn(ID:&str, Target:&str, Kind:&str, Inputs:&[&str]) -> Rule::Type {
	let mut Each = Rule::Type {
		Derivation:String::from("test"),

		Digest:String::new(),

		ID:String::from(ID),

		Inputs:Inputs.iter().map(|Each| String::from(*Each)).collect(),

		Kind:String::from(Kind),

		Target:String::from(Target),
	};

	Each.Digest = Rule::Digest::Fn(&Each);

	Each
}
