//! # LibraryStore::Test::Discard::ack_with_answers_null_for_a_non_string_error_type: ack with answers null for a non string error type
//!
//! ## Contract
//!
//! - `Fn` pins the `ack_with_answers_null_for_a_non_string_error_type` case as
//!   authored.

#[test]
fn Fn() {

	#[derive(Debug)]
	enum Other {
		_Unused,
	}

	assert!(
		Discard::Ack_With::Fn::<Other>(Discard::Reason::DiscardReasonRow::New(
			"Test:NoOp"
		))
		.expect("ack_with")
		.is_null()
	);
}

use LibraryStore::Foundation::Discard;
