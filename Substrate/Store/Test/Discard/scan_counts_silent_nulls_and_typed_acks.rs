//! # LibraryStore::Test::Discard::scan_counts_silent_nulls_and_typed_acks: scan counts silent nulls and typed acks
//!
//! ## Contract
//!
//! - `Fn` pins the `scan_counts_silent_nulls_and_typed_acks` case as authored.

#[test]
fn Fn() {
	let Source = r#"
		fn F() {
			let _ = Ok(Value::Null);
			let _ = Ok(json!(null));
			let _ = Discard::Ack(Discard::Reason::New("Test:NoOp"));
			// Ok(Value::Null) in a comment is not a fact.
		}
	"#;

	let Scan = Discard::Scan_Source::Fn(Source).expect("scan");

	assert_eq!(Scan.Silent, 2);

	assert_eq!(Scan.Typed, 1);

	let Macro = r#"macro_rules! M { () => { Ok(Value::Null) }; }"#;

	assert_eq!(Discard::Scan_Source::Fn(Macro).expect("macro scan").Silent, 1);

	assert!(Discard::Scan_Source::Fn("not rust").is_err());
}

use LibraryStore::Foundation::Discard;
