//! # Eliminate::Test::Integration::TypeAnnotation: typed bindings inline with the type carried
//!
//! ## Contract
//!
//! - `TypeAnnotationKept` and `TypeAnnotatedArrayKept`: assert a typed `let`
//!   inlines with its annotation carried in a typed block `{ let Eliminated: T
//!   = init; Eliminated }`.
//! - `MUST` carry the annotation to the use site (mechanism:
//!   `assert_eliminates`).
//!
//! ## Limits
//!
//! - Proves only these two snippets; it does not prove every typed binding
//!   inlines where a typed block is legal.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

//! Schema index: declares the test leaves under `TypeAnnotation/`; each leaf
//! owns one test.
#[path = "TypeAnnotation/TypeAnnotationKept.rs"]
pub mod TypeAnnotationKept;

#[path = "TypeAnnotation/TypeAnnotatedArrayKept.rs"]
pub mod TypeAnnotatedArrayKept;
