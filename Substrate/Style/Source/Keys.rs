//! # Style::Keys: sort the keys of object-like literals
//!
//! ## Contract
//!
//! - `Rule::Is_Script::Fn(Path:&Path) -> bool`: whether the path has a script
//!   extension (`ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs`).
//! - `Collect::Transform_TypeScript::Fn(Source:&str, Path:&Path) -> String`:
//!   the sorted text, or the source unchanged when it does not parse.
//! - `MUST` replace only the entry spans; every separator (comma, blank line,
//!   indentation) stays in its slot and a same-line trailing comment travels
//!   with its entry (mechanism: `Sort::Attach_Comments::Fn`,
//!   `Sort::Rewrite_Container::Fn`).
//! - `MUST` leave a container alone with fewer than two entries, and a TS
//!   object with a spread or computed key (mechanism: `Entries.len() >= 2`,
//!   `Valid`).
//!
//! ## Limits
//!
//! - Does not normalise spacing or indentation; Prettier and the emitters own
//!   that.
//! - Attaches only leading comment-only lines and a same-line trailing comment
//!   to an entry.
//!
//! Cohesive mechanism: `Entry::KeysEntryRow`,
//! `Object_Literal::KeysObject_Literal`, `Sort::Fn`
//! and `Sort::Rewrite_Range::Fn` are shared by the TypeScript sort here and the
//! Rust `json!` sort in `Maintain`, so both keep the same slot-preserving
//! rewrite.
//!
//! Because: a literal map is read by key, so its order is noise a reader pays
//! for on every edit.

pub mod Collect;

pub mod Object_Literal;

pub mod Entry;

pub mod Rule;

pub mod Sort;

#[cfg(test)]
mod Tests;
