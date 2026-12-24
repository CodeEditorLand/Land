//! # LibraryStore::Test::Support::Lifecycle::Transition::Family: Family fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Family` fixture.

pub fn Fn(Name:&str, Module:&str, Members:&[&str]) -> StateFamily::Type {
	StateFamily::Type {
		Line:1,

		Members:Members.iter().map(|Each| String::from(*Each)).collect(),

		Module:String::from(Module),

		Name:String::from(Name),
	}
}

use LibraryStore::Lifecycle::Event;
use LibraryStore::Lifecycle::StateFamily;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
