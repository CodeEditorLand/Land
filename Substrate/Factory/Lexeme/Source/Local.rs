//! # Lexeme::Local: generic local-lexeme expansion
//!
//! ## Contract
//!
//! - `Local!(V, Alias_Text(...))` MUST read the calling crate's `L! { local V
//!   ... }`, compile with `Lexical`, and expand through `Table::Expand`
//!   stamping call-site shape-name span.
//! - A call not `Name(Arg, ...)` or pipe, a local lexicon without matching
//!   `local <Name>`, or unknown shape/atom/arity/pipe MUST be refused.
//!
//! ## Limits
//!
//! - One generic proc macro serves every local lexicon name.
//! - `L!` emits the forwarding wrapper automatically.
//!
//! Schema index: declares the local-lexeme children; each leaf owns one unit.

pub mod Cache;

pub mod Entry;

pub mod Expand;

pub mod Local_Table;

pub mod Request;
