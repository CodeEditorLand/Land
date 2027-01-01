//! # Syntactic::TypeScript::Model::Declare: declaration rows of the model
//!
//! ## Contract
//!
//! - `Kind::Enum` is the declaration class; `Declaration::DeclareDeclaration`,
//!   `Type_Member::DeclareType_Member`, `Type_Decl::DeclareType_Decl`,
//!   `Import_Decl::DeclareImport_Decl`, `Import::DeclareImport` and
//!   `Patch::DeclarePatch` are the typed declaration rows.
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
