//! # Syntactic::TypeScript::Machine::Read: read a module into the model
//!
//! ## Contract
//!
//! - `Collect::Fn`, `Declaration::Fn`, `Variables::Fn`, `Expression_Kind::Fn`,
//!   `Push::Fn`, `Find_Initializer::Fn` and `Initializer::Fn` MUST collect the
//!   parsed module inventory and locate declaration initialisers.
//!
//! ## Limits
//!
//! - OXC inventory only; no rendering or commit.

pub mod Collect;

pub mod Declaration;

pub mod Expression_Kind;

pub mod Find_Initializer;

pub mod Initializer;

pub mod Push;

pub mod Variables;
