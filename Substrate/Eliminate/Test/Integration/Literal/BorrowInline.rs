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

//! Schema index: declares the test leaves under `BorrowInline/`; each leaf owns
//! one test.
#[path = "BorrowInline/BorrowInlined.rs"]
pub mod BorrowInlined;

#[path = "BorrowInline/BorrowOfInlineExprCompiles.rs"]
pub mod BorrowOfInlineExprCompiles;
