//! # Composite::Atlas: one recursive, self-describing module graph
//!
//! ## Contract
//!
//! - `Node` is `{ ID, Kind, Parent, Attributes }`; `Atlas` is the unique sorted
//!   node set plus a digest over its canonical text.
//! - `Atlas::New` MUST refuse an empty id or kind, a duplicate id, a missing
//!   parent, a self-parent, a parent cycle, an attribute without a key, a
//!   duplicate attribute key, and a delimiter in an id, kind or attribute.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//! - `Find`, `Children`, `Depth` and `Count` MUST read the tree without I/O.
//!
//! ## Limits
//!
//! - A flat node set with parent links; nesting is expressed by `Parent`, not
//!   by recursive values. No executable operations or regions.
//! - Pure value: no filesystem walk, no parser and no Element names.

pub mod Node;

pub mod Atlas;

pub mod Attributes;
