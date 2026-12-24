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

#[path = "Entry/LanguageOf.rs"]
pub(in crate::Stage::TypeScript) mod LanguageOf;

#[path = "Entry/Loop.rs"]
pub(in crate::Stage::TypeScript) mod Loop;

#[path = "Entry/Parses.rs"]
pub(in crate::Stage::TypeScript) mod Parses;

#[path = "Entry/Pass.rs"]
pub(in crate::Stage::TypeScript) mod Pass;

#[path = "Entry/Run.rs"]
pub(in crate::Stage::TypeScript) mod Run;
