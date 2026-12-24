//! # Eliminate::Stage::TypeScript::Entry: the pass loop and the parse boundary
//!
//! ## Contract
//!
//! - `Run::Fn`/`Loop::Fn`/`Pass::Fn`: the guard dispatch, the repeat-until-none
//!   loop and one binding pass.
//! - `Parses::Fn`/`LanguageOf::Fn`: the parse boundary and the extension
//!   mapping.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub(in crate::Stage::TypeScript) mod LanguageOf;

pub(in crate::Stage::TypeScript) mod Loop;

pub(in crate::Stage::TypeScript) mod Parses;

pub(in crate::Stage::TypeScript) mod Pass;

pub(in crate::Stage::TypeScript) mod Run;
