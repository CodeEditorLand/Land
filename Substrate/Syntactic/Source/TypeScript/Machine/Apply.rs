//! # Syntactic::TypeScript::Machine::Apply: apply typed declarations to OXC
//!
//! ## Contract
//!
//! - `Apply_Declaration::Fn`, `Apply_Variable::Fn`, `Apply_Type_Alias::Fn`,
//!   `Build_Interface_Body::Fn`, `Apply_Type_Decl::Fn`, `Validate_Module::Fn`,
//!   `Replace::Fn` and `Append::Fn` MUST apply typed values, types and members
//!   to the parsed OXC AST and preserve authored text outside the replaced
//!   span.
//!
//! ## Limits
//!
//! - AST mutation only; no file I/O.

pub mod Append;

pub mod Apply_Declaration;

pub mod Apply_Type_Alias;

pub mod Apply_Type_Decl;

pub mod Apply_Variable;

pub mod Build_Interface_Body;

pub mod Replace;

pub mod Validate_Module;
