//! # Syntactic::Summary: what a source file declares, in one shape
//!
//! ## Contract
//!
//! - One summary MUST carry language, declared items, imported modules and
//!   bytes read.
//! - An item without a kind MUST be refused; a language guessed from content
//!   MUST be refused (language is stated).
//!
//! ## Limits
//!
//! - One shape for TypeScript and Rust; consumers do not know the parser.
//! - Filtering is the only purpose of the summary.

pub mod Item;

pub mod Type;
