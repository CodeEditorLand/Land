//! # Lexeme::Compile: compile the shared lexicon once per thread
//!
//! ## Contract
//!
//! - The shared `Factory/Source/Definition.rs` block MUST compile through
//!   `Factory::Global::Compile::Fn()` and cache the folded table in a
//!   thread-local
//!   `Rc` stripped of invocation spans (`Table::Neutral`).
//! - A definition that does not compile MUST return `Err(String)` and be
//!   rendered by `Error::Fn` as `compile_error!`.
//!
//! ## Limits
//!
//! - `Expand` stamps every template token with call-site span at expansion.
//! - One table per thread; no per-call recompile.
//!
//! Schema index: declares the compile cache and the compile entry; each leaf
//! owns one unit.

pub mod Cache;

pub mod Fn;
