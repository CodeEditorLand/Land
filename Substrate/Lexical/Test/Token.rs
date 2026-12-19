//! # Lexical::Test::Token: tokenising and plural-tolerant matching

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
