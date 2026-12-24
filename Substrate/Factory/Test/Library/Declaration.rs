//! # Factory::Test::Library::Declaration: declaration parsing and duplicate errors
//!
//! ## Contract
//!
//! - `Declaration::All::Fn` MUST parse kind, name and fields; duplicate error
//!   codes and names MUST be refused.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Declaration_Parses_Kind_Name_And_Fields;

pub mod Errors_Refuse_Duplicates;
