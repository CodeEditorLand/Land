//! # Spatial::Cell: pure S2 cell address algebra
//!
//! ## Contract
//!
//! - Cell keys MUST be canonical 16-hex u64; `Address::Parse_Key::Fn` MUST
//!   refuse anything else.
//! - `Tree::Parent::Fn`/`Tree::Child::Fn`/`Tree::Contains::Fn`/
//!   `Tree::Range::Fn` MUST implement the u64 S2 layout with no external S2
//!   crate.
//! - `Embed::Cell_Of_Path::Fn` MUST derive a cell from path parts
//!   deterministically; `Region::Cover::Fn` MUST sort/dedup valid 16-hex keys
//!   into a comma-joined cover, `Region::Path_Cells::Fn` MUST split `>`-joined
//!   paths in order, and `Region::Validate_Path::Fn`/`Validate_Region::Fn` MUST
//!   parse every cell key and refuse the first invalid one.
//!
//! ## Limits
//!
//! - Pure u64 arithmetic only; no store or family rows.
//! - Row validation and `Digest_For` stay in
//!   `Store::Inventory::S2::Family::Cell`.

pub mod Address;

pub mod Embed;

pub mod Region;

pub mod Tree;
