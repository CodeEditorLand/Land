//! # Syntactic::TypeScript::Machine::Render: render generated declarations
//!
//! ## Contract
//!
//! - `Value_Text::Fn`, `Render_Stub::Fn`, `Render_Program::Fn`,
//!   `Declaration_Source::Fn` and `Module_Source::Fn` MUST render generated
//!   values and declaration skeletons through `oxc_codegen`.
//!
//! ## Limits
//!
//! - Rendering only; no write or commit.

pub mod Declaration_Source;

pub mod Module_Source;

pub mod Render_Program;

pub mod Render_Stub;

pub mod Type_Decl_Source;

pub mod Type_Text;

pub mod Value_Text;
