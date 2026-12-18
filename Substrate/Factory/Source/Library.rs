//! # Factory: the domain-neutral lexeme language and expander
//!
//! ## Contract
//!
//! - `Global` MUST compile the shared `L!` block once; `Local` MUST compile a
//!   crate's `L! { local ... }` blocks.
//! - `Expand` MUST replace every lexeme call with its ordinary Rust expression,
//!   resolve `Bind` through a `Provider`, and prune lexeme imports/`L!` blocks.
//! - `Declaration` MUST parse `Declare! { Kind Name { Field: value } }` into
//!   owned records.
//! - `Tree`/`Build` MUST expand an authored source directory into
//!   `$OUT_DIR/Factory/` deterministically.
//! - An unknown shape/atom, wrong arity, malformed pipe, missing provider
//!   value, malformed declaration, leftover lexeme call, or syntax error MUST
//!   be returned with path/message.
//!
//! ## Limits
//!
//! - Domain-neutral only: no project, editor, database or consumer names.
//! - The expansion engine lives in `Lexical`; this crate is the shared
//!   instance, surface and file rewrite.
//! - No type checking or tooling; the target compiler supplies those after
//!   expansion.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod Build;

pub mod Declaration;

pub mod Expand;

pub mod Global;

pub mod Local;

pub mod Provider;

pub mod Reference;

pub mod Report;

pub mod Tree;
