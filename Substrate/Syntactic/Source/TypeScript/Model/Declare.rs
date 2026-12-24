//! # Syntactic::TypeScript::Model::Declare: declaration rows of the model
//!
//! ## Contract
//!
//! - `Kind::Enum` is the declaration class; `Declaration::Struct`,
//!   `Type_Member::Struct`, `Type_Decl::Struct`, `Import_Decl::Struct`,
//!   `Import::Struct` and `Patch::Struct` are the typed declaration rows.
//!
//! ## Limits
//!
//! - Data rows only; no I/O, parse or render.

pub mod Declaration;

pub mod Import;

pub mod Import_Decl;

pub mod Kind;

pub mod Patch;

pub mod Type_Decl;

pub mod Type_Member;
