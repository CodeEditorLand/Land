//! # LibraryStore::Test::Discard::ack_answers_null_and_keeps_its_reason: ack answers null and keeps its reason
//!
//! ## Contract
//!
//! - `Fn` pins the `ack_answers_null_and_keeps_its_reason` case as authored.

#[test]
fn Fn() {
	let Reason = Discard::Reason::Struct::New("Test:NoOp");

	assert_eq!(Reason.As_Str(), "Test:NoOp");

	let Value = Discard::Ack::Fn(Reason).expect("ack");

	assert!(Value.is_null());
}

use LibraryStore::Foundation::Discard;
