//! # Style::Keys::Tests::KeepsSpreadObjectAlone: spread skipping
//!
//! ## Contract
//!
//! - A TypeScript object with a spread property is left alone.
//!
//! ## Limits
//!
//! - One spread object only.

#[test]
fn Fn() {

	let Source = "const X = { b: 1, ...Y };\n";

	assert_eq!(Script(Source), Source);
}

use super::Script::Fn as Script;
