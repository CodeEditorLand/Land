//! # Hosted: filesystem, JSON and Rust source helpers
//!
//! ## Contract
//!
//! - `Walk` owns sorted directory traversal (`Files`, `Entries`,
//!   `Directories`).
//! - `File` owns file reads, writes, copies and directory setup.
//! - `Escape` owns canonical HTML and Rust-string escaping (`HTML`, `Rust`).
//! - `HTML` owns structured HTML elements and prose escaping (`Tag`, `Attr`,
//!   `Text`, `Raw`, `Fragment`, `Escape`).
//! - `Hex` owns lowercase hex encoding (`Fn`).
//! - `Digest` owns SHA-256 file and byte digests (`File`, `Bytes_Fn`).
//! - `JSON` owns JSON file reads and writes over `Tabular::JSON`.
//! - `Coverage` owns `Coverage.json` observed-surface loading.
//! - `Dictionary` owns `Dictionary.json` surface-set loading and validation.
//! - `ExtHostRPC` owns `ExtHostRPC/<Shape>[/$<method>]` surface splitting and
//!   grouping by shape.
//! - `Map` owns map-row reading, field access and exact-row filtering.
//! - `Code` owns Rust source rendering and const reading (`quote` + `syn`).
//! - `Comparison` owns comparison-pair receipt metadata (`Pair`).
//! - `Markdown` owns markdown document composition (`Document`, `Heading`,
//!   `Paragraph`, `Bullet`, `CodeBlock`).
//! - `TS` owns structured TypeScript emitter nodes (`Interface`, `Field`,
//!   `TypeAlias`, `Method`, `Function`, `Declare`, `Const`, `Object`, `Call`,
//!   `Block`, `Document`, expressions and statements).
//! - `Template` owns parameterised asset substitution (`Apply`, `Items`,
//!   `Lines`).
//! - `Text` owns text composition and source splicing (`Builder`, `Join`,
//!   `Splice`, `Replace_Case_Insensitive`).
//! - `Line` owns line-oriented output (`Join`, `End`, `Block`).
//! - `ProcessKind` owns event row process-kind classification (`Fn`).
//! - `SourceFamily` owns corroboration source-family classification and
//!   independence lineage checks (`Family_Of`, `Lineage_Of`,
//!   `Independent_Families`, `Independent`).
//! - `Provenance` owns the generated-file banner spellings (`Line`,
//!   `Markdown`).
//! - `Predicate` owns the closed predicate grammar, its three-valued evaluation
//!   and the evaluator (`Enum`, `Evaluation`, `Evaluate`).
//! - `BuildVersion` owns the `Build_Version!` macro expanding `Identity` from
//!   `LAND_BUILD_IDENTITY` or `CARGO_PKG_VERSION`.
//! - `CLI_Main` owns the `CLI_Main!(CLI)` macro expanding the parse/run/exit
//!   `main` used by the CLI binaries.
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

pub mod BuildVersion;

pub mod CLI_Main;

pub mod Comparison;

pub mod Coverage;

pub mod Dictionary;

pub mod Digest;

pub mod Escape;

pub mod ExtHostRPC;

pub mod File;

pub mod HTML;

pub mod Hex;

pub mod JSON;

pub mod Map;

pub mod Markdown;

pub mod Line;

pub mod ProcessKind;

pub mod Predicate;

pub mod SourceFamily;

pub mod Provenance;

/// Structured Rust emitter nodes (struct, field, const table, block).
pub mod Rust;

pub mod TS;

pub mod Template;

pub mod Text;

pub mod URL;

pub mod Walk;
