//! # Hosted::Test::Behavior::Text: source splice regression
//!
//! ## Contract
//!
//! - `Splice_Refuses_Multibyte_Boundary`: `Text::Splice` MUST refuse edits
//!   whose boundaries split a UTF-8 character.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Text/Splice_Refuses_Multibyte_Boundary.rs"]
pub mod Splice_Refuses_Multibyte_Boundary;
