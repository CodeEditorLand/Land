//! # Lexical::Lexeme::Piece::Tree: delimited groups and token-tree nodes
//!
//! ## Contract
//!
//! - `Group::Struct` MUST carry the delimiter and child pieces; `Piece::Enum`
//!   MUST be either one leaf or one group.
//!
//! ## Limits
//!
//! - Owned tree nodes only; no spans beyond each leaf.

pub mod Group;
