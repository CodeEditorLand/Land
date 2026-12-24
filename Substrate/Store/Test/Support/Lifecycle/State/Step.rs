//! # LibraryStore::Test::Support::Lifecycle::State::Step: Step fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Step` fixture.

use LibraryStore::Lifecycle::Delta;
use LibraryStore::Lifecycle::State;
use crate::Support::Lifecycle::State::Start::Fn as Start;

pub fn Fn(
	From:i64,

	To:i64,

	Before:&str,

	After:&str,

	DirtyTo:bool,
) -> Delta::Type {
	Delta::Type {
		AfterDigest:String::from(After),

		BeforeDigest:String::from(Before),

		Changes:Vec::new(),

		DirtyFrom:false,

		DirtyTo,

		State:Start().Key(),

		VersionFrom:From,

		VersionTo:To,
	}
}
