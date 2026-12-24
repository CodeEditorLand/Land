//! # LibraryStore::Test::Support::Lifecycle::Transition::Event_Row: Event Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Event_Row` fixture.

pub fn Fn(Module:&str, Name:&str) -> Event::Type {
	Event::Type {
		Line:2,

		Module:String::from(Module),

		Name:String::from(Name),

		Service:String::from("Doc"),

		Signature:String::from("run(): void"),
	}
}

use LibraryStore::Lifecycle::Event;
use LibraryStore::Lifecycle::StateFamily;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
