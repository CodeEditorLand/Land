//! # Hosted::Test::Behavior::File: file canonicalisation regression
//!
//! ## Contract
//!
//! - `Canonical_Drops_Windows_Verbatim_Prefix`: `File::Canonical::Fn` MUST drop
//!   a Windows `\\?\` verbatim disk prefix and MUST still fall back to the
//!   original path when canonicalisation fails.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Canonical_Drops_Windows_Verbatim_Prefix;
