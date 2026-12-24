//! # Test: the definition compiler's own suite
//!
//! ## Contract
//!
//! - Four checks MUST pin shape folding, `Then` folding like `|>`, cycle
//!   refusal with path, and refusal beyond depth 64.
//! - Tests MUST assert what `Compile` answers against the proc_macro2 compiler.
//!
//! ## Limits
//!
//! - Recursion is the one part that can fail on a valid-looking block.
//! - Tests only; no production code.

//! Schema index: declares the test leaves under `Test/`; each leaf owns one
//! test.

#[path = "Test/a_shape_folds_into_a_shape.rs"]
pub mod a_shape_folds_into_a_shape;

#[path = "Test/a_then_pipe_folds_like_the_bar_pipe.rs"]
pub mod a_then_pipe_folds_like_the_bar_pipe;

#[path = "Test/a_cycle_is_refused_by_path.rs"]
pub mod a_cycle_is_refused_by_path;

#[path = "Test/a_fold_deeper_than_64_is_refused.rs"]
pub mod a_fold_deeper_than_64_is_refused;

#[path = "Test/Support.rs"]
pub mod Support;
