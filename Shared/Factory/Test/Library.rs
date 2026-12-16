//! # Factory tests: the shapes equal the chains they replace
//!
//! ## What this is
//!
//! Each test computes one value twice: once with the combinator chain the
//! tree writes today, once with the `Factory::T!` call that names it.
//! The assertion is `assert_eq!`, not a token comparison, so a shape that
//! compiles but changes behaviour fails.
//!
//! ## Why it exists
//!
//! The answer to the only question that matters before a reduction: does the
//! template produce the same value, including the absent, default and
//! refusal branches? The token text is the shape's business; the value is the
//! contract.
//!
//! ## What it refuses
//!
//! - A shape that only matches the happy path: the tests exercise a missing
//!   key, a wrong JSON type, an empty slice and a poisoned lock.

#![allow(non_snake_case, dead_code, unused_imports)]

use Factory::T;
use serde_json::{Value, json};

fn Object() -> Value {
	json!({ "commandId":"editor.action", "line":12, "handle":"h" })
}

#[test]
fn text_equals_the_chain() {
	let Param = Object();

	let Before = Param.get("commandId").and_then(Value::as_str).unwrap_or("");

	let After = T!(Texted(Param, "commandId", ""));

	assert_eq!(Before, After);

	assert_eq!(After, "editor.action");

	// Absent key: the fallback, not a panic.
	assert_eq!(T!(Texted(Param, "missing", "fallback")), "fallback");

	// Wrong JSON type: `as_str` is None, so the fallback wins.
	assert_eq!(T!(Texted(Param, "line", "fallback")), "fallback");
}

#[test]
fn owned_equals_the_chain() {
	let Param = Object();

	let Before = Param
		.get("commandId")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let After:String = Factory::T!(Owned(Param, "commandId", ""));

	assert_eq!(Before, After);

	assert_eq!(After, "editor.action");

	let Absent:String = T!(Owned(Param, "missing", ""));

	assert_eq!(Absent, "");
}

#[test]
fn number_equals_the_chain() {
	let Param = Object();

	let Before = Param.get("line").and_then(Value::as_u64).unwrap_or(0);

	let After = T!(Numbered(Param, "line", 0));

	assert_eq!(Before, After);

	assert_eq!(After, 12);

	assert_eq!(T!(Numbered(Param, "commandId", 0)), 0);
}

#[test]
fn digest_equals_the_chain() {
	let Prior =
		serde_json::to_vec(&json!({ "Digest":"abc123" })).expect("json");

	let Before:String = serde_json::from_slice::<Value>(&Prior)
		.ok()
		.and_then(|Each| {
			Each.get("Digest")
				.and_then(|Each| Each.as_str())
				.map(|Each| Each.to_string())
		})
		.unwrap_or_default();

	let After:String = T!(Digest(&Prior, "Digest"));

	assert_eq!(Before, After);

	assert_eq!(After, "abc123");

	// Not JSON at all: the chain defaults to empty.
	let Garbage = b"not json".to_vec();

	let Defaulted:String = T!(Digest(&Garbage, "Digest"));

	assert_eq!(Defaulted, "");
}

#[test]
fn locked_equals_the_chain() {
	use std::sync::Mutex;

	let Cell = Mutex::new(7u32);

	let Before = *Cell.lock().unwrap_or_else(|Each| Each.into_inner());

	let After = *Factory::T!(Locked(Cell));

	assert_eq!(Before, After);

	assert_eq!(After, 7);

	// A poisoned lock still reads its inner value, both ways.
	let Cell = Mutex::new(9u32);

	let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
		let _Guard = Cell.lock().expect("unpoisoned");

		panic!("poison the lock");
	}));

	let Before = *Cell.lock().unwrap_or_else(|Each| Each.into_inner());

	let After = *Factory::T!(Locked(Cell));

	assert_eq!(Before, After);

	assert_eq!(After, 9);
}

#[test]
fn since_equals_the_chain() {
	use std::time::{Duration, SystemTime};

	let Time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);

	let Before = Time
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap_or_default()
		.as_secs();

	let After = T!(Since(Time));

	assert_eq!(Before, After);

	assert_eq!(After, 1_700_000_000);
}

#[test]
fn first_text_equals_the_chain() {
	let Argument:Vec<Value> = vec![json!("uri"), json!("other")];

	let Before = Argument
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| "label:getBase requires uri".to_string());

	let After = T!(Head(&Argument, "label:getBase requires uri"));

	assert_eq!(Before.expect("present"), After.expect("present"));

	let Empty:Vec<Value> = Vec::new();

	let Before = Empty
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| "label:getBase requires uri".to_string());

	let After = T!(Head(&Empty, "label:getBase requires uri"));

	assert_eq!(Before.expect_err("absent"), After.expect_err("absent"));
}

#[test]
fn the_mountain_helpers_are_shapes() {
	// Mountain has two hand-written helper modules for the same families:
	// `Track/.../Utilities/Params.rs` (`str_at`, `val_at`, ...) over `&Value`
	// and `IPC/.../Utilities/JSONValueHelpers.rs` (`arg_str`, `arg_val`, ...)
	// over `&[Value]`. One `Text` covers both because `Value::get` takes a key
	// or an index.
	let Argument:Vec<Value> = vec![json!("uri"), json!(7)];

	let Argument_Text = Argument.get(0).and_then(Value::as_str).unwrap_or("");

	assert_eq!(Argument_Text, T!(Texted(&Argument, 0, "")));

	let Argument_Value = Argument.get(1).cloned().unwrap_or(Value::Null);

	assert_eq!(Argument_Value, T!(Valued(&Argument, 1)));

	let Param = Object();

	let Text_At = Param.get("commandId").and_then(Value::as_str).unwrap_or("");

	assert_eq!(Text_At, T!(Texted(Param, "commandId", "")));

	let Value_At = Param.get("line").cloned().unwrap_or(Value::Null);

	assert_eq!(Value_At, T!(Valued(Param, "line")));

	let Missing = Param.get("absent").cloned().unwrap_or(Value::Null);

	assert_eq!(Missing, T!(Valued(Param, "absent")));

	assert_eq!(T!(Valued(Param, "absent")), Value::Null);
}

#[test]
fn the_atomic_lexemes_equal_their_chains() {
	use std::path::Path;

	// Grandparent: two Parent atoms.
	let At_Path = Path::new("/a/b/c");

	assert_eq!(
		T!(Parented(At_Path)),
		At_Path.parent().and_then(|Each| Each.parent())
	);

	// Try: one Text atom.
	let Bad:Result<u8, &str> = Err("bad");

	assert_eq!(T!(Try(Bad)).unwrap_err(), "bad");

	// Or_Map: Map then Or.
	assert!(T!(Or_Map(Some(5u32), |Count| Count > 3, false)));

	assert!(!T!(Or_Map(None::<u32>, |Count| Count > 3, false)));

	// Text: Iterate, Map, Collect.
	let Item:Vec<&str> = vec!["a", "b"];

	let Text:Vec<String> = T!(Texted_List(Item));

	assert_eq!(Text, vec!["a".to_string(), "b".to_string()]);

	// Name_Of / Extension: the path atoms.
	assert_eq!(T!(Name(At_Path)), Some("c"));

	assert_eq!(T!(Extension(Path::new("a/b.rs"))), Some("rs"));

	// The generic Option / Result shapes: one atom each.
	let Some_Value:Option<u32> = Some(7);

	assert_eq!(T!(Or(Some_Value, 0)), 7);

	assert_eq!(T!(Default(None::<u32>)), 0);

	assert_eq!(T!(Lift(Ok::<u32, &str>(1))), Some(1));

	let None_Value:Option<u32> = None;

	assert_eq!(T!(Require(None_Value, "missing")).unwrap_err(), "missing");

	let Fail:Result<u8, &str> = Err("boom");

	assert_eq!(
		T!(Context(Fail, "begin_write")).unwrap_err(),
		"begin_write: boom"
	);

	// A call-site pipe of granular atoms equals the named shape.
	let Param = Object();

	let Piped = T!(Param |> Key("commandId") |> Texted |> Or(""));

	let Named = T!(Texted(Param, "commandId", ""));

	assert_eq!(Piped, Named);

	assert_eq!(Piped, "editor.action");

	// Context_At: a two-placeholder message, template shape.
	let Parse:Result<u8, &str> = Err("boom");

	assert_eq!(
		T!(Spanned(Parse, "diagnostic `{}`: {}", "k")).unwrap_err(),
		"diagnostic `k`: boom"
	);
}

#[derive(Clone)]
struct FakeKey(&'static str);

impl FakeKey {
	fn value(&self) -> &str { self.0 }
}

struct FakeTable {
	Row:Vec<Result<(FakeKey, FakeKey), &'static str>>,
}

impl FakeTable {
	fn iter(
		&self,
	) -> Result<
		std::vec::IntoIter<Result<(FakeKey, FakeKey), &'static str>>,
		&'static str,
	> {
		Ok(self.Row.clone().into_iter())
	}
}

struct FakeService {
	ID:String,
}

struct FakeKeyed {
	Name:String,
}

impl FakeKeyed {
	fn Key(&self) -> &str { &self.Name }
}

#[test]
fn the_store_lexemes_equal_their_chains() {
	let Table = FakeTable {
		Row:vec![
			Ok((FakeKey("a"), FakeKey("x"))),
			Err("bad row"),
			Ok((FakeKey("b"), FakeKey("y"))),
		],
	};

	let Key:Vec<String> = T!(Keyed(Table)).expect("keys");

	assert_eq!(Key, vec!["a".to_string(), "b".to_string()]);

	let Row:Result<Vec<FakeService>, String> = Ok(vec![
		FakeService { ID:"svc.a".to_string() },
		FakeService { ID:"svc.b".to_string() },
	]);

	let ID:Vec<String> = T!(Identified(Row));

	assert_eq!(ID, vec!["svc.a".to_string(), "svc.b".to_string()]);

	let Item:Vec<FakeKeyed> = vec![
		FakeKeyed { Name:"k1".to_string() },
		FakeKeyed { Name:"k2".to_string() },
	];

	let Key_Text:Vec<&str> = T!(Keyed_List(Item));

	assert_eq!(Key_Text, vec!["k1", "k2"]);
}

#[test]
fn the_reference_is_derived_from_the_tables() {
	Factory::reference!();

	assert!(
		Reference.contains("| 1 | `Texted` | `Value, Key, Fallback` |"),
		"{Reference}"
	);

	assert!(
		Reference.contains("Key(Key) |> Texted |> Or(Fallback)"),
		"{Reference}"
	);

	assert!(Reference.contains("T!(Digest(Prior, Key))"), "{Reference}");

	assert!(Reference.contains("Atom: Key(Key), First, Texted"), "{Reference}");
}

#[test]
fn a_crate_can_have_its_own_lexicon() {
	mod Local {
		use Lexicon::L;

		L! {
			local

			atom Key(Key) = quote { #Input.get(#Key) };

			atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };

			atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

			shape Texted_At(Value, Key, Fallback) =
				Value |> Key(Key) |> Texted |> Or(Fallback);
		}

		pub fn Run(Param:&serde_json::Value) -> String {
			T!(Texted_At(Param, "commandId", "")).to_string()
		}
	}

	assert_eq!(Local::Run(&Object()), "editor.action");
}

#[test]
fn a_named_local_lexicon_uses_its_own_macro() {
	mod Named {
		use Lexicon::L;

		L! {
			local V

			atom Key(Key) = quote { #Input.get(#Key) };

			atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };

			atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

			shape Texted_At(Value, Key, Fallback) =
				Value |> Key(Key) |> Texted |> Or(Fallback);
		}

		pub fn Run(Param:&serde_json::Value) -> String {
			V!(Texted_At(Param, "commandId", "")).to_string()
		}
	}

	assert_eq!(Named::Run(&Object()), "editor.action");
}

#[test]
fn a_local_shape_folds_into_another_shape() {
	mod Folded {
		use Lexicon::L;

		L! {
			local

			atom Key(Key) = quote { #Input.get(#Key) };

			atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };

			atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

			atom Genic = quote { #Input.to_string() };

			shape Texted(Value, Key, Fallback) =
				Value |> Key(Key) |> Texted |> Or(Fallback);

			shape Owned(Value, Key, Fallback) =
				Value |> Texted(Key, Fallback) |> Genic;
		}

		pub fn Run(Param:&serde_json::Value) -> String {
			T!(Owned(Param, "commandId", ""))
		}
	}

	assert_eq!(Folded::Run(&Object()), "editor.action");
}

#[test]
fn a_then_pipe_equals_the_bar_pipe() {
	let Param = Object();

	let Then_Piped = T!(Param Then Key("commandId") Then Texted Then Or(""));

	let Mixed = T!(Param |> Key("commandId") Then Texted |> Or(""));

	let Named = T!(Texted(Param, "commandId", ""));

	assert_eq!(Then_Piped, Named);

	assert_eq!(Mixed, Named);
}

#[test]
fn a_shape_step_in_a_call_pipe_equals_the_shape() {
	let Param = Object();

	let Piped = T!(Param |> Texted("commandId", ""));

	let Named = T!(Texted(Param, "commandId", ""));

	assert_eq!(Piped, Named);

	assert_eq!(Piped, "editor.action");
}
