//! # FactoryMacro tests: shared `T!` and local `L!` in memory
//!
//! `T!` expands against the shared lexicon; `L! { local V ... }` compiles to a
//! `macro_rules! V` arm per shape, so authored files keep full Factory syntax
//! and rust-analyzer can expand both in memory.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

use FactoryMacro::{L, T};

L! {
	local V

	atom Twice = quote { (#Input) * 2 };

	shape Double(Value) = Value |> Twice;
}

#[test]
fn shared_shape_expands_in_memory() {
	assert_eq!(T!(Or(Some(1), 0)), 1);
}

#[test]
fn local_shape_expands_through_macro_rules() {
	assert_eq!(V!(Double(21)), 42);
}
