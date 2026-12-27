//! # Hosted::Test::Behavior::Text: source splice regression
//!
//! ## Contract
//!
//! - `Splice_Refuses_Multibyte_Boundary`: `Text::Splice` MUST refuse edits
//!   whose boundaries split a UTF-8 character.
//! - `Flag_Parses_And_Truthy_Accepts_Enabled`: `Text::Flag::Parse` MUST return
//!   `None` for an unrecognised token and `Text::Truthy::Fn` MUST accept the
//!   standard enabled spellings.
//! - `Ascii_Case_Prefix_And_Suffix_Ignore_Case`: the allocation-free ASCII
//!   prefix/suffix helpers MUST fold ASCII case.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Text/Splice_Refuses_Multibyte_Boundary.rs"]
pub mod Splice_Refuses_Multibyte_Boundary;

#[path = "Text/Splice_Refuses_Equal_Zero_Length_Spans.rs"]
pub mod Splice_Refuses_Equal_Zero_Length_Spans;

#[path = "Text/Flag_Parses_And_Truthy_Accepts_Enabled.rs"]
pub mod Flag_Parses_And_Truthy_Accepts_Enabled;

#[path = "Text/Ascii_Case_Prefix_And_Suffix_Ignore_Case.rs"]
pub mod Ascii_Case_Prefix_And_Suffix_Ignore_Case;
