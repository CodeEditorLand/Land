//! # Hosted: filesystem, JSON and Rust source helpers
//!
//! ## Contract
//!
//! - `Walk` owns sorted directory traversal (`Files`, `Entries`,
//!   `Directories`).
//! - `File` owns file reads, writes, copies and directory setup.
//! - `JSON` owns JSON file reads and writes over `Tabular::JSON`.
//! - `Code` owns Rust source rendering and const reading (`quote` + `syn`).
//!
//! ## Limits
//!
//! - No Element, product or author names.
//! - `Home` is not part of this crate.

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

pub mod Code;

pub mod File;

pub mod JSON;

pub mod Walk;
