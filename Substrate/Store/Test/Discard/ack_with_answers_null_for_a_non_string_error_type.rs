//! # LibraryStore::Test::Discard::ack_with_answers_null_for_a_non_string_error_type: ack with answers null for a non string error type
//!
//! ## Contract
//!
//! - `Fn` pins the `ack_with_answers_null_for_a_non_string_error_type` case as authored.

use LibraryStore::Foundation::Discard;

#[test]
fn Fn() {
	#[derive(Debug)]
	enum Other {
		_Unused,
	}

	let Value = Discard::Ack_With::Fn::<Other>(Discard::Reason::Struct::New("Test:NoOp"))
		.expect("ack_with");

	assert!(Value.is_null());
}
