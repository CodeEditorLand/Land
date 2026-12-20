//! # Lexical::Test::Token: tokenising and plural-tolerant matching
//!
//! ## Contract
//!
//! - `Tokens(<Name>)` MUST split PascalCase into lowercase words, keeping
//!   single uppercase letters as separate tokens (`VSCodeAPI` yields `["v",
//!   "s", "code", "a", "p", "i"]`).
//! - `Same(<Left>, <Right>)` MUST be true for identical words and for a
//!   singular/plural pair, and false for unrelated words.
//! - `Key(<Name>)` MUST drop a `Provide` prefix, keep only alphanumerics in
//!   lowercase and remove separators such as `-`.
//!
//! ## Limits
//!
//! - Only the listed sample identifiers are asserted; other acronym patterns
//!   and irregular plurals are not covered.
//! - No Unicode identifiers are tested.
//!
//! Because: token matching drives lexical lookup, so its split and plural
//! rules must be exact.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Lexical::Token::{Key, Same, Tokens};

#[test]
fn Tokens_Splits_PascalCase_Into_Lowercase() {

	assert_eq!(Tokens("openTextDocument"), vec!["open", "text", "document"]);

	assert_eq!(Tokens("VSCodeAPI"), vec!["v", "s", "code", "a", "p", "i"]);

	assert_eq!(Tokens("ProvideDefinition"), vec!["provide", "definition"]);
}

#[test]
fn Same_Accepts_Exact_And_Plural_Pairs() {

	assert!(Same("lens", "lens"));

	assert!(Same("lens", "lenses"));

	assert!(Same("ranges", "range"));

	assert!(!Same("lens", "range"));
}

#[test]
fn Key_Drops_Provider_Prefix_And_Keeps_Alphanumerics() {

	assert_eq!(Key("ProvideDefinition"), "definition");

	assert_eq!(Key("PrepareCallHierarchy"), "callhierarchy");

	assert_eq!(Key("Type-Definition"), "typedefinition");
}
