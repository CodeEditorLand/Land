//! # Hosted::Test::Boundary: boundary runtime round-trip, limit, policy, scan and fuzz tests
//!
//! ## Contract
//!
//! - `Encode::Fn` then `Decode::Fn` round-trips every JSON value within the
//!   default bounds.
//! - Depth, byte, node, string, array and object limits return typed errors;
//!   malformed text returns `MalformedJSON`.
//! - `Record::Fn` applies `Reject`/`Allow`, refuses forbidden keys and
//!   non-objects.
//! - `Scan::Fn` reports raw JSON tokens on code lines, skips comments and
//!   `boundary-runtime` marker lines.
//! - Deterministic fuzz: 300 random JSON values round-trip and 1500 random
//!   texts never panic.
//!
//! ## Limits
//!
//! - The fuzz generator is deterministic (fixed seed) and bounded in depth.
//! - Not compiled by this lane (no cargo builds); `rustfmt --check` is the
//!   static gate applied here.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

fn Next(State: &mut u64) -> u64 {

	*State = State
		.wrapping_mul(6_364_136_223_846_793_005)
		.wrapping_add(1_442_695_040_888_963_407);

	*State >> 33
}

fn RandomValue(State: &mut u64, Depth: usize) -> serde_json::Value {

	let Pick = Next(State) % if Depth == 0 { 5 } else { 8 };

	match Pick {
		0 => serde_json::Value::Null,

		1 => serde_json::Value::Bool(Next(State) % 2 == 0),

		2 => serde_json::json!((Next(State) % 1_000_000) as i64 - 500_000),

		3 => {
			serde_json::Value::String(
				["", "a", "héllo", "😀", "\"\\\n"][(Next(State) % 5) as usize]
					.to_string(),
			)
		},

		4 => serde_json::json!((Next(State) % 10_000) as f64 / 100.0),

		5 => {
			let Count = (Next(State) % 5) as usize;

			serde_json::Value::Array(
				(0..Count).map(|_| RandomValue(State, Depth - 1)).collect(),
			)
		},

		_ => {
			let Count = (Next(State) % 5) as usize;

			let mut Map = serde_json::Map::new();

			for Index in 0..Count {
				Map.insert(format!("k{Index}"), RandomValue(State, Depth - 1));
			}

			serde_json::Value::Object(Map)
		},
	}
}

#[test]
fn RoundTripsAndRejectsMalformed() {

	let Limit = Limit::Default();

	for Value in [
		serde_json::json!(null),

		serde_json::json!(true),

		serde_json::json!(12.5),

		serde_json::json!("héllo 😀"),

		serde_json::json!([1, "two", null, { "Nested": [true, false] }]),

		serde_json::json!({ "a": 1, "b": [2, 3], "c": { "d": "e" } }),
	] {
		let Text = Encode::Fn(&Value, &Limit).unwrap();

		let Decoded = Decode::Fn(&Text, &Limit).unwrap();

		assert_eq!(Decoded, Value);
	}

	for Text in ["", "{", "{\"a\":1} trailing", "undefined"] {
		let Error = Decode::Fn(Text, &Limit).unwrap_err();

		assert_eq!(Error.Code, Error::ErrorCode::MalformedJSON);

		assert_eq!(Error.Path, "$");
	}

	assert_eq!(
		Encode::Fn(&serde_json::json!({ "a": 1 }), &Limit).unwrap(),

		"{\"a\":1}"
	);
}

#[test]
fn EnforcesLimitsAndForbiddenKeys() {

	let Limit = Limit::Default();

	assert_eq!(
		Decode::Fn(
			"1234567890",

			&Limit::BoundaryLimit { MaxBytes: 4, ..Limit.clone() }
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::SizeExceeded
	);

	assert_eq!(
		Decode::Fn(
			"[[[]]]",

			&Limit::BoundaryLimit { MaxDepth: 1, ..Limit.clone() }
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::DepthExceeded
	);

	assert!(
		Decode::Fn(
			"[[1]]",

			&Limit::BoundaryLimit { MaxDepth: 1, ..Limit.clone() }
		)
		.is_ok()
	);

	assert_eq!(
		Decode::Fn(
			"{\"a\":{\"b\":1}}",

			&Limit::BoundaryLimit { MaxNodes: 2, ..Limit.clone() }
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::NodeCountExceeded
	);

	assert_eq!(
		Encode::Fn(
			&serde_json::json!("abcd"),

			&Limit::BoundaryLimit { MaxStringLength: 3, ..Limit.clone() }
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::SizeExceeded
	);

	assert_eq!(
		Encode::Fn(
			&serde_json::json!([1, 2]),

			&Limit::BoundaryLimit { MaxArrayLength: 1, ..Limit.clone() }
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::SizeExceeded
	);

	assert_eq!(
		Encode::Fn(
			&serde_json::json!({ "a": 1, "b": 2 }),

			&Limit::BoundaryLimit { MaxObjectKeys: 1, ..Limit.clone() }
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::SizeExceeded
	);

	for Text in [
		"{\"__proto__\":{}}",

		"{\"constructor\":1}",

		"{\"a\":{\"prototype\":1}}",
	] {
		assert_eq!(
			Decode::Fn(Text, &Limit).unwrap_err().Code,

			Error::ErrorCode::ForbiddenKey
		);
	}

	assert!(
		Decode::Fn(
			"{\"__proto__\":1}",

			&Limit::BoundaryLimit { ForbiddenKeys: vec![], ..Limit.clone() }
		)
		.is_ok()
	);

	assert!(
		Encode::Fn(
			&serde_json::json!(1),

			&Limit::BoundaryLimit { MaxBytes: 0, ..Limit.clone() }
		)
		.is_err()
	);
}

#[test]
fn ChecksRecordPolicy() {

	let Limit = Limit::Default();

	let Value = serde_json::json!({ "Extra": 2, "Known": 1 });

	assert_eq!(
		Record::Fn(&Value, "DTO", Some(&["Known"]), &Limit).unwrap_err().Code,

		Error::ErrorCode::UnknownField
	);

	let Allow = Limit::BoundaryLimit {
		UnknownFields: Limit::UnknownFieldPolicy::Allow,
		..Limit.clone()
	};

	assert_eq!(
		Record::Fn(&Value, "DTO", Some(&["Known"]), &Allow).unwrap().len(),

		2
	);

	assert_eq!(Record::Fn(&Value, "DTO", None, &Limit).unwrap().len(), 2);

	assert_eq!(
		Record::Fn(&serde_json::json!([1]), "DTO", None, &Limit)
			.unwrap_err()
			.Code,

		Error::ErrorCode::InvalidType
	);

	assert_eq!(
		Record::Fn(
			&serde_json::json!({ "constructor": 1 }),

			"DTO",

			Some(&["constructor"]),

			&Limit
		)
		.unwrap_err()
		.Code,

		Error::ErrorCode::ForbiddenKey
	);
}

#[test]
fn ScansRawTokens() {

	let Source = [
		"const Parsed = JSON.parse(Text);",

		"// JSON.parse(Text) in a comment",

		"const Allow = JSON.parse(Text); // boundary-runtime",

		"let Value = serde_json::json!({});",

		"let Decoded = serde_json::from_str::<Value>(Text)?;",
	]
	.join("\n");

	let Hits = Scan::Fn(&Source, Scan::DefaultTokens);

	assert_eq!(Hits.len(), 3);

	assert_eq!(Hits[0].Line, 1);

	assert_eq!(Hits[0].Token, "JSON.parse(");

	assert_eq!(Hits[1].Line, 4);

	assert_eq!(Hits[1].Token, "serde_json::json!");

	assert_eq!(Hits[2].Line, 5);

	assert_eq!(Hits[2].Token, "serde_json::from_str");

	assert!(Scan::Fn("", Scan::DefaultTokens).is_empty());
}

#[test]
fn FuzzRoundTripAndHostileText() {

	let Limit = Limit::Default();

	let mut State = 0x5EED_1234_u64;

	for _ in 0..300 {
		let Value = RandomValue(&mut State, 4);

		let Text = Encode::Fn(&Value, &Limit).unwrap();

		let Decoded = Decode::Fn(&Text, &Limit).unwrap();

		assert_eq!(Decoded, Value);
	}

	let Alphabet: Vec<char> =
		"{}[],:\"\\0123456789abcdefghijklmnopqrstuvwxyz \n\t".chars().collect();

	for _ in 0..1500 {
		let Length = (Next(&mut State) % 48) as usize;

		let Text: String = (0..Length)
			.map(|_| Alphabet[(Next(&mut State) as usize) % Alphabet.len()])
			.collect();

		let Limit = Limit::BoundaryLimit {
			MaxDepth: 16,

			MaxNodes: 200,
			..Limit.clone()
		};

		let _ = Decode::Fn(&Text, &Limit);
	}
}

use Hosted::Boundary::{Decode, Encode, Error, Limit, Record, Scan};
