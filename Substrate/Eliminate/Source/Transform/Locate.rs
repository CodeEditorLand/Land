//! # Eliminate::Transform::Locate: where a read sits and how to edit it
//!
//! ## Contract
//!
//! - `Find::LocateFind`/`Find::Fn`: the located read and its wrap rule.
//! - `Edit::LocateEdit`/`Edit::Fn::Fn`: validated byte-range edits.
//! - `Span::Fn`/`Span::Tokens::Fn`/`Span::Delete::Fn`: spans and token ranges
//!   as byte offsets.
//! - `Site::Fn`: the index of the first statement that reads the target.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.

pub mod Edit;

pub mod Find;

pub mod Site;

pub mod Span;
