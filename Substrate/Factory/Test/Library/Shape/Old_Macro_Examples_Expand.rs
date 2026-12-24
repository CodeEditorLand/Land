//! # Factory::Test::Library::Shape::Old_Macro_Examples_Expand: old macro examples
//!
//! ## Contract
//!
//! - The old `Texted`, `Digest`, `Locked`, `Since` and `Spanned` macro examples
//!   MUST expand to the same Rust as the shared lexicon shapes.

#[test]
fn Fn() {
	let Texted = Expand_Only(
		r#"fn f(P:&serde_json::Value) { let _ = T!(Texted(P, "k", "")); }"#,
	);
	assert!(
		Has(
			&Texted,
			".get(\"k\").and_then(::serde_json::Value::as_str).unwrap_or(\"\")"
		),
		"{Texted}"
	);

	let Digest =
		Expand_Only(r#"fn f(P:&[u8]) { let _ = T!(Digest(P, "Digest")); }"#);
	assert!(
		Has(
			&Digest,
			"::serde_json::from_slice::<::serde_json::Value>(&P).ok()"
		),
		"{Digest}"
	);

	let Locked = Expand_Only(
		r#"fn f(C:&std::sync::Mutex<u32>) { let _ = T!(Locked(C)); }"#,
	);
	assert!(
		Has(&Locked, ".lock().unwrap_or_else(|Each| Each.into_inner())"),
		"{Locked}"
	);

	let Since = Expand_Only(
		r#"fn f(T:std::time::SystemTime) { let _ = T!(Since(T)); }"#,
	);
	assert!(Has(&Since, "duration_since(::std::time::UNIX_EPOCH)"), "{Since}");
	assert!(Has(&Since, ".as_secs()"), "{Since}");

	let Spanned = Expand_Only(
		r#"fn f(B:&[u8]) { let _ = T!(Spanned(serde_json::from_slice(B), "diagnostic `{}`: {}", "K")); }"#,
	);
	assert!(
		Has(&Spanned, "format!(\"diagnostic `{}`: {}\", \"K\", Problem)"),
		"{Spanned}"
	);
}

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;
