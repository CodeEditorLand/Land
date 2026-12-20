//! # Eliminate::Test::Integration::BorrowInline: borrows inline, method calls inline into borrows
//!
//! ## Contract
//!
//! - `BorrowInlined`: assert `let X = &FOO; bar(X);` becomes `bar(&FOO);` and
//!   compiles.
//! - `BorrowOfInlineExprCompiles`: assert a method-call initialiser
//!   (`Base.join("window1")`) is inlined into the borrow that uses it.
//! - `MUST` inline a plain borrow initialiser and a call initialiser evaluated
//!   first in the following statement (mechanism:
//!   `assert_eliminates_and_compiles`, `assert_eliminates`).
//!
//! ## Limits
//!
//! - `BorrowOfInlineExprCompiles` does not compile its snippet; the assertion
//!   is textual only.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

/// Assert a plain borrow initialiser is inlined and the result compiles.
#[test]
fn BorrowInlined() {
	super::assert_eliminates_and_compiles(
		"fn f() { let X = &FOO; bar(X); }",
		"fn f() { bar(&FOO); }",
		"static FOO: i32 = 0; fn bar(_: &i32) {}",
		"BorrowInline__BorrowInlined",
	);
}

/// Assert a method-call initialiser is inlined into the borrow that uses it.
#[test]
fn BorrowOfInlineExprCompiles() {
	super::assert_eliminates(
		r#"
            use std::path::PathBuf;
            pub fn Fn(Base: &PathBuf) -> std::io::Result<()> {
                let Directory = Base.join("window1");

                std::fs::create_dir_all(&Directory)?;

                Ok(())
            }
        "#,
		r#"
            use std::path::PathBuf;
            pub fn Fn(Base: &PathBuf) -> std::io::Result<()> {
                std::fs::create_dir_all(&Base.join("window1"))?;

                Ok(())
            }
        "#,
	);
}
