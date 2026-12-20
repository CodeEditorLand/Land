//! # Eliminate::Test::Integration::MatchScrutinee: method-call and match initialisers inline
//!
//! ## Contract
//!
//! - `OptionBindingIntoMatchScrutinee` and `MatchArmWithEarlyReturnInlined`:
//!   assert a `let` bound to a method call or a `match` expression inlines into
//!   the following statement.
//! - `MUST` inline them when the read is evaluated first (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove the transform inlines
//!   every scrutinee elsewhere.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a `let` bound to a method call used as a `match` scrutinee inlines.
#[test]
fn OptionBindingIntoMatchScrutinee() {
	super::assert_eliminates(
		r#"fn f(items: &[u64]) -> Result<u64, String> {
            let TermID = items.iter().copied().find(|x| *x > 0);
            match TermID {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
		r#"fn f(items: &[u64]) -> Result<u64, String> {
            match items.iter().copied().find(|x| *x > 0) {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
	);
}

/// Assert a `let` bound to a `match` whose arm returns early inlines.
#[test]
fn MatchArmWithEarlyReturnInlined() {
	super::assert_eliminates(
		r#"fn f(x: Option<i32>) -> Result<i32, ()> {
            let Key = match x {
                Some(K) => K,
                None => return Ok(0),
            };
            Ok(Key * 2)
        }"#,
		r#"fn f(x: Option<i32>) -> Result<i32, ()> {
            Ok((match x {
                Some(K) => K,
                None => return Ok(0),
            }) * 2)
        }"#,
	);
}
