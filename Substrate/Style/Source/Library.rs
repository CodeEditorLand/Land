//! # Style: canonical TypeScript formatting rules
//!
//! ## Contract
//!
//! - `Blank`: the blank-line rule and the OXC token/AST projection that feeds
//!   it (one parse boundary shared through `Syntactic`).
//! - `Keys`: the object-key sort and the AST walk that collects containers.
//! - `LineEnding`: line-ending and final-newline normalisation.
//! - `MUST` keep the rules pure: text in, text out; no file reads, no writes,
//!   no walk and no outcome type.
//!
//! ## Limits
//!
//! - Covers TypeScript and JavaScript source only; Rust formatting stays in
//!   `Maintain` where `rustfmt` owns the final layout.
//! - Does not format spacing or indentation; Prettier and the emitters own
//!   that, while these rules own the blank lines and the key order.
//!
//! Because: both `dum Format` and every emitter must produce the same layout,
//! so the rules live below both and neither restates them.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

pub mod Blank;

pub mod Keys;

pub mod LineEnding;
