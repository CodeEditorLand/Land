//! # Eliminate::Test::Integration::Idempotent: a second pass is a no-op
//!
//! ## Contract
//!
//! - `Idempotent`: assert the first pass changes `fn f() -> i32 { let X = 5i32;
//!   X }`, the second pass returns `None`, and the first-pass output compiles.
//! - `MUST` produce no further change on its own output (mechanism:
//!   `assert!(Second.is_none())`).
//! - Refuses a first pass that makes no change (mechanism: `.expect(...)`
//!   panics).
//!
//! ## Limits
//!
//! - Does not compile the second-pass input separately; only the first-pass
//!   output is compiled.

/// Assert the transform is idempotent and its first-pass output compiles.
#[test]
fn Idempotent() {

	let ResolvedOptions = Options::Struct::Default();

	let First = Transform::Apply::Preserve::Fn(
		r#"fn f() -> i32 { let X = 5i32; X }"#,

		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should produce a change");

	assert!(
		Transform::Apply::Preserve::Fn(&First, &ResolvedOptions)
			.unwrap()
			.is_none(),

		"second pass must be a no-op:\n{}",

		First
	);

	// Compile the first-pass output to prove it is valid Rust.
	let Code =
		format!("#![allow(unused, dead_code, non_snake_case)]\n{}", First);

	crate::Support::CompileSupport::Compile::Fn(
		&Code,

		"Idempotent__Idempotent",
	);
}

use Eliminate::{Contract::Options, Transform};
