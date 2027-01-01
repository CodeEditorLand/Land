//! # LibraryStore::Foundation::Discard: typed null acknowledgements and the silent-null scan
//!
//! ## Contract
//!
//! - `Reason::DiscardReasonRow` MUST name why a handler intentionally answers `null`;
//!   `Ack::Fn(Reason)` / `Ack_With::Fn::<E>(Reason)` is the only intentional
//!   null acknowledgement.
//! - `Unhandled::Fn(Command)` MUST return an error for a channel method no
//!   handler serves; it MUST NOT answer `null`.
//! - `Routed::Fn(Outcome, Command)` MUST pass a handler result through and turn
//!   a missing route (`None`) into `Unhandled(Command)`.
//! - `Scan_Source::Fn(Source)` MUST count raw `Ok(Value::Null)` /
//!   `Ok(json!(null))` call expressions (`Silent`) and `Discard::Ack::Fn` /
//!   `Discard::Ack_With::Fn` calls (`Typed`) from the parsed Rust AST;
//!   comments, string literals and match patterns are not facts. Expression and
//!   statement macro invocations (`effect!`, `Compositional::Trigger!`,
//!   `assert_eq!`) are not descended into by the AST visitor; item-position
//!   macro bodies (`macro_rules!` definitions and item macros) are
//!   token-scanned for the two raw forms.
//! - Refuses malformed Rust source with an error (mechanism: `Result` from
//!   `syn::parse_file`).
//!
//! ## Limits
//!
//! - The scan counts exact AST null-return forms across every product Element
//!   source tree its boundary gate enables it for (Mountain, Common and every
//!   Element delegating to `Common::Boundary::Report::With(..., true)`); it
//!   does not prove a handler's reason is semantically true.
//! - The scan is intentionally not narrowed to the IPC dispatch table:
//!   language-feature routing, user-data sync, workspace/command handlers and
//!   environment providers also answer null, and every intentional null MUST
//!   carry a typed reason. Test expectations inside `assert!`/`assert_eq!`/
//!   `matches!` and match patterns (`Ok(Value::Null) =>`) are not returns and
//!   are not counted; intentional nulls inside expression macros are migrated
//!   to `Discard::Ack` by convention even though the AST visitor cannot see
//!   them.
//! - Reason text is static metadata; `Ack` does not log it.
//! - Item macro bodies are token-scanned because `syn` does not parse
//!   `macro_rules!` arms as expressions; expression macro tokens are opaque to
//!   the visitor.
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
//! `Routed::Fn` refuse an absent handler, and `Scan_Source::Fn` counts raw
//! nulls versus typed acks while ignoring comments, strings and match patterns.

#[path = "Discard/Acks.rs"]
pub mod Acks;

#[path = "Discard/Scanning.rs"]
pub mod Scanning;

pub use Acks::*;

pub use Scanning::*;
