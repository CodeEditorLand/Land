//! # TestSupport::SourceTree: one recursive router and leaves source reader for tests
//!
//! ## Contract
//!
//! - Declares `Leaf` (root-relative path plus text), `Leaves` (the one recursive
//!   `.rs` router-plus-tree walk that feeds future derived `SourceInventory`
//!   rows), `Walk` (the shared recursive file walker with extension and
//!   directory-name filters behind `Leaves` and the per-test collectors), `Read`
//!   (each leaf text followed by a newline) and `Trimmed` (the same
//!   concatenation with leading inner doc comments and attributes dropped).
//! - `Copy` and `Copy_Directory` own the one file and recursive tree copy
//!   helpers behind the per-test fixture copies.
//!
//! ## Limits
//!
//! - One shared Rust reader; JavaScript and TypeScript test targets keep their
//!   own ESM reader in `Script/Test/lib/source-tree.mjs`.

pub mod Copy;

pub mod Copy_Directory;

pub mod Leaf;

pub mod Leaves;

pub mod Read;

pub mod Trimmed;

pub mod Walk;
