//! # Factory::Test::Expand::Entry: source expansion and refusals
//!
//! ## Contract
//!
//! - Plain and empty sources pass through, global and qualified lexeme calls
//!   expand, unloaded local macros stay untouched and unknown shapes, unknown
//!   global shapes and unlexable sources refuse with the path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Entry/Expand_Fn_Simple_Sources_And_Refusals.rs"]
pub mod Expand_Fn_Simple_Sources_And_Refusals;

#[path = "Entry/Expand_Prunes_Lexeme_Items_And_Skips_L_Blocks.rs"]
pub mod Expand_Prunes_Lexeme_Items_And_Skips_L_Blocks;
