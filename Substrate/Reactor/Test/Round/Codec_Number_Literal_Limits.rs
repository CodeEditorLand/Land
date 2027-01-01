//! # Reactor::Test::Round::Codec_Number_Literal_Limits: documented numeric literal bounds
//!
//! ## Contract
//!
//! - Decimal, hex, binary and octal numeric literals with valid `_` separators
//!   MUST parse as `Shape::LiteralNumber` and validate equal JSON numbers.
//! - BigInt literals (`123n`) MUST NOT be numeric literal shapes; they fall
//!   back to a permissive `Shape::Unknown` that accepts every JSON value.
//! - A finite numeric literal beyond `f64` range (for example `1e999`) MUST
//!   parse as `LiteralNumber` but MUST NOT match any finite JSON number.
//!
//! ## Limits
//!
//! - This suite pins the documented out-of-contract behavior for BigInt and
//!   overflowed literals; it does not claim arbitrary-precision validation.

use ::Reactor::Codec::Shape;

use serde_json::json;

#[test]
fn Numeric_Literals_Still_Validate_Equal_JSON_Numbers() {

	assert_eq!(Shape::Parse("123"), Shape::LiteralNumber("123".to_owned()));

	assert!(Shape::Parse("123").Accepts_JSON(&json!(123)));

	assert!(Shape::Parse("123").Accepts_JSON(&json!(123.0)));

	assert!(!Shape::Parse("123").Accepts_JSON(&json!(124)));

	assert!(Shape::Parse("0x1F").Accepts_JSON(&json!(31)));

	assert!(Shape::Parse("0b1010").Accepts_JSON(&json!(10)));

	assert!(Shape::Parse("0o17").Accepts_JSON(&json!(15)));

	assert!(Shape::Parse("1_000").Accepts_JSON(&json!(1000)));

	// A malformed separator is not a numeric literal and degrades to Unknown.
	assert_eq!(Shape::Parse("1__000"), Shape::Unknown);
}

#[test]
fn BigInt_Literals_Degrade_To_Permissive_Unknown() {

	let shape = Shape::Parse("123n");

	assert_eq!(shape, Shape::Unknown);

	assert_eq!(shape.Unknown_Count(), 1);

	// Documented permissive fallback: every JSON value is accepted.
	assert!(shape.Accepts_JSON(&json!(123)));

	assert!(shape.Accepts_JSON(&json!("123n")));

	assert!(shape.Accepts_JSON(&json!(null)));

	assert!(shape.Accepts_JSON(&json!([1, 2, 3])));

	assert_eq!(Shape::Parse("0xFFn"), Shape::Unknown);

	assert_eq!(Shape::Parse("-42n"), Shape::Unknown);
}

#[test]
fn Huge_Numeric_Literals_Never_Match_Finite_JSON_Numbers() {

	let shape = Shape::Parse("1e999");

	assert_eq!(shape, Shape::LiteralNumber("1e999".to_owned()));

	assert!(!shape.Accepts_JSON(&json!(1.0)));

	assert!(!shape.Accepts_JSON(&json!(f64::MAX)));

	assert!(!shape.Accepts_JSON(&json!(0)));

	// Negative overflow behaves the same way.
	let negative = Shape::Parse("-1e999");

	assert_eq!(negative, Shape::LiteralNumber("-1e999".to_owned()));

	assert!(!negative.Accepts_JSON(&json!(-1.0)));

	assert!(!negative.Accepts_JSON(&json!(f64::MIN)));
}
