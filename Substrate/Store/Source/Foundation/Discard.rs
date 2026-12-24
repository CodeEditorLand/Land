//! # LibraryStore::Foundation::Discard: typed null acknowledgements and the silent-null scan
//!
//! ## Contract
//!
//! - `Reason::Struct` MUST name why a handler intentionally answers `null`;
//!   `Ack::Fn(Reason)` is the only intentional null acknowledgement.
//! - `Unhandled::Fn(Command)` MUST return an error for a channel method no handler
//!   serves; it MUST NOT answer `null`.
//! - `Routed::Fn(Outcome, Command)` MUST pass a handler result through and turn a
//!   missing route (`None`) into `Unhandled(Command)`.
//! - `Scan_Source::Fn(Source)` MUST count raw `Ok(Value::Null)` / `Ok(json!(null))`
//!   expressions (`Silent`) and `Discard::Ack::Fn` calls (`Typed`) from the Rust
//!   AST; comments and string literals are not facts.
//! - Refuses malformed Rust source with an error (mechanism: `Result` from
//!   `syn::parse_file`).
//!
//! ## Limits
//!
//! - The scan counts exact null-return forms used by the IPC dispatch table; it
//!   does not prove a handler's reason is semantically true.
//! - Reason text is static metadata; `Ack` does not log it.
//! - Macro bodies are token-scanned because `syn` does not parse `macro_rules!`
//!   arms as expressions.
//!
//! ## Categories
//!
//! - `Acks` groups `Reason`, `Ack`, `Ack_With`, `Unhandled` and `Routed`.
//! - `Scanning` groups `Scan`, `Counter`, `Path_Ends`, `Is_Null_Value` and
//!   `Scan_Source`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Discard::<Child>`) remains valid.
//!
//! ## Test harness
//!
//! `Test/Discard.rs` proves `Ack::Fn` answers `null`, `Unhandled::Fn` and
//! `Routed::Fn` refuse an absent handler, and `Scan_Source::Fn` counts raw nulls
//! versus typed acks while ignoring comments.

#[path = "Discard/Acks.rs"]
pub mod Acks;

#[path = "Discard/Scanning.rs"]
pub mod Scanning;

pub use Acks::*;

pub use Scanning::*;
