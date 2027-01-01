//! # Lexical::Test::Piece: token-tree conversion, trivia and rendering helpers
//!
//! ## Contract
//!
//! - `Convert::From_Stream::Fn`/`Convert::To_Stream::Fn` MUST round-trip
//!   proc-macro token trees and keep all three group delimiters.
//! - `Text::Trim::Fn`/`Text::Normalize::Fn` MUST drop outer trivia and collapse
//!   internal whitespace only where two adjacent pieces need a space.
//! - `Text::Is_Punct::Fn`/`Text::Neutralize::Fn`/`Token::Leaf::TokenLeaf`
//!   constructors MUST agree on kinds and text.
//!
//! ## Limits
//!
//! - Fixed token samples only; no exhaustive Unicode or raw-ident coverage.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Piece/`; each leaf owns one
//! test.

#[path = "Piece/Stream_Round_Trips_And_Keeps_All_Delimiters.rs"]
pub mod Stream_Round_Trips_And_Keeps_All_Delimiters;

#[path = "Piece/From_Group_Preserves_Delimiter_And_Children.rs"]
pub mod From_Group_Preserves_Delimiter_And_Children;

#[path = "Piece/Leaf_Constructors_Set_Kinds_And_Predicates.rs"]
pub mod Leaf_Constructors_Set_Kinds_And_Predicates;

#[path = "Piece/Trim_And_Normalize_Collapse_Only_Where_Needed.rs"]
pub mod Trim_And_Normalize_Collapse_Only_Where_Needed;

#[path = "Piece/Is_Punct_Requires_A_Non_Ident_Leaf.rs"]
pub mod Is_Punct_Requires_A_Non_Ident_Leaf;

#[path = "Piece/Neutralize_Preserves_Structure_And_Text.rs"]
pub mod Neutralize_Preserves_Structure_And_Text;

#[path = "Piece/Support.rs"]
pub mod Support;
