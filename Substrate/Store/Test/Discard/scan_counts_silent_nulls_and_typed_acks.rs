//! # LibraryStore::Test::Discard::scan_counts_silent_nulls_and_typed_acks: scan counts silent nulls and typed acks
//!
//! ## Contract
//!
//! - `Fn` pins the `scan_counts_silent_nulls_and_typed_acks` case as authored.

#[test]
fn Fn() {

	let Scan = Discard::Scan_Source::Fn(
		r#"
		fn F() {
			let _ = Ok(Value::Null);
			let _ = Ok(json!(null));
			let _ = Discard::Ack(Discard::Reason::New("Test:NoOp"));
			let _ = Discard::Ack::Fn(Discard::Reason::New("Test:NoOp"));
			let _ = Discard::Ack_With::Fn::<String>(Discard::Reason::New("Test:NoOp"));
			let Text = "Ok(Value::Null)";
			match Outcome {
				Ok(Value::Null) => {},
				_ => {},
			}
			let _ = matches!(Outcome, Ok(Value::Null));
			effect!(run_time, { Ok(json!(null)) });
			// Ok(Value::Null) in a comment is not a fact.
		}
	"#,
	)
	.expect("scan");

	assert_eq!(Scan.Silent, 2);

	assert_eq!(Scan.Typed, 3);

	assert_eq!(
		Discard::Scan_Source::Fn(
			r#"macro_rules! M { () => { Ok(Value::Null) }; }"#
		)
		.expect("macro scan")
		.Silent,

		1
	);

	let Pattern = Discard::Scan_Source::Fn(
		r#"fn F() { match Outcome { Ok(Value::Null) => {}, _ => {} } }"#,
	)
	.expect("pattern scan");

	assert_eq!(Pattern.Silent, 0, "a match pattern is not a null return");

	assert_eq!(Pattern.Typed, 0);

	let Expression_Macro = Discard::Scan_Source::Fn(
		r#"fn F() { effect!(run_time, { Ok(json!(null)) }); }"#,
	)
	.expect("expression macro scan");

	assert_eq!(
		Expression_Macro.Silent, 0,

		"expression macro bodies are outside the AST scan"
	);

	let String_Literal =
		Discard::Scan_Source::Fn(r#"fn F() { let Text = "Ok(Value::Null)"; }"#)
			.expect("string literal scan");

	assert_eq!(String_Literal.Silent, 0);

	assert_eq!(String_Literal.Typed, 0);

	assert!(Discard::Scan_Source::Fn("not rust").is_err());
}

use LibraryStore::Foundation::Discard;
