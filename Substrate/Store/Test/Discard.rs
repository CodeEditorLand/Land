//! # LibraryStore::Test::Discard: typed null acknowledgements and the silent-null scan
//!
//! ## Contract
//!
//! - `Discard::Ack(Reason)` MUST answer `null` and carry its reason text.
//! - `Discard::Ack_With::<E>(Reason)` MUST answer `null` for a non-`String`
//!   error type.
//! - `Discard::Unhandled` and `Discard::Routed(None, ...)` MUST return an
//!   error, never `null`.
//! - `Discard::Scan_Source` MUST count raw `Ok(Value::Null)` /
//!   `Ok(json!(null))` expressions as `Silent` and `Discard::Ack` calls as
//!   `Typed`, ignoring comments and refusing malformed Rust source.
//!
//! ## Limits
//!
//! - The scan checks exact dispatch-table forms; semantic truth of a reason is
//!   not provable here.

use LibraryStore::Discard;

#[test]
fn ack_answers_null_and_keeps_its_reason() {

	let Reason = Discard::Reason::New("Test:NoOp");

	assert_eq!(Reason.As_Str(), "Test:NoOp");

	let Value = Discard::Ack(Reason).expect("ack");

	assert!(Value.is_null());
}

#[test]
fn ack_with_answers_null_for_a_non_string_error_type() {

	#[derive(Debug)]
	enum Other {
		_Unused,
	}

	let Value = Discard::Ack_With::<Other>(Discard::Reason::New("Test:NoOp"))
		.expect("ack_with");

	assert!(Value.is_null());
}

#[test]
fn unhandled_and_routed_refuse_a_missing_route() {

	let Err(Error) = Discard::Unhandled("x:y") else {
		panic!("an unhandled command must be an error");
	};

	assert!(Error.contains("unimplemented"));

	assert!(Discard::Routed(None, "x:y").is_err());

	assert_eq!(
		Discard::Routed(Some(Ok(serde_json::json!(1))), "x:y").expect("routed"),

		serde_json::json!(1)
	);
}

#[test]
fn scan_counts_silent_nulls_and_typed_acks() {

	let Source = r#"
		fn F() {
			let _ = Ok(Value::Null);
			let _ = Ok(json!(null));
			let _ = Discard::Ack(Discard::Reason::New("Test:NoOp"));
			// Ok(Value::Null) in a comment is not a fact.
		}
	"#;

	let Scan = Discard::Scan_Source(Source).expect("scan");

	assert_eq!(Scan.Silent, 2);

	assert_eq!(Scan.Typed, 1);

	let Macro = r#"macro_rules! M { () => { Ok(Value::Null) }; }"#;

	assert_eq!(Discard::Scan_Source(Macro).expect("macro scan").Silent, 1);

	assert!(Discard::Scan_Source("not rust").is_err());
}
