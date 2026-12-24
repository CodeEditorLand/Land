//! # Hosted::SourceFamily::Family: source label classification
//!
//! ## Contract
//!
//! - `Probe::Const`, `Oracle::Const`, `Replay::Const`, `Static::Const`,
//!   `Unknown::Const`: the declared family names.
//! - `Classify::Fn(<Source>) -> &'static str`: classifies a corroboration
//!   source label into `Probe` (`Harness/Events.json` / `Events.json`),
//!   `Oracle` (`OracleExecution.json`), `Replay` (`Replay.json`), `Static`
//!   (`Policy.json` / `Unobservable.json`) or `Unknown`. A leading `<family>:`
//!   prefix is honored (`probe:`, `oracle:`, `replay:`, `static:`, `policy:`,
//!   `unobservable:`); bare ledger names are matched by path suffix.
//! - `MUST` honor the prefix case-insensitively before suffix matching
//!   (mechanism: the `split_once(':')` match).
//!
//! ## Limits
//!
//! - Pure string classification; no file reads.
//! - An unrecognised prefix falls through to suffix matching; a label with an
//!   unknown suffix is `Unknown`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Classify;

pub mod Oracle;

pub mod Probe;

pub mod Replay;

pub mod Static;

pub mod Unknown;
