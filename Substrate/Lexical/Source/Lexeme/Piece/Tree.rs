//! # Lexical::Lexeme::Piece::Tree: delimited groups and token-tree nodes
//!
//! ## Contract
//!
//! - `Group::TreeGroup` MUST carry the delimiter and child pieces; `Piece::LexemePiece`
//!   MUST be either one leaf or one group.
//!
//! ## Limits
//!
//! - Owned tree nodes only; no spans beyond each leaf.

pub mod Group;
