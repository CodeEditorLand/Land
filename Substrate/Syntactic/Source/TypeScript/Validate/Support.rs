//! # Syntactic::TypeScript::Validate::Support: compiler run plumbing
//!
//! ## Contract
//!
//! - `Arguments::Fn`, `Current::Fn`, `Normalise::Fn`, `Execute::Fn`,
//!   `Run_Overlay::Fn`, `Convert::Fn` and `Lock::Const` MUST build the compiler
//!   arguments, run one in-process tsrs session under the process lock and
//!   collect structured diagnostics.
//!
//! ## Limits
//!
//! - No disk writes; every run passes `--noEmit`.

pub mod Arguments;

pub mod Convert;

pub mod Current;

pub mod Execute;

pub mod Lock;

pub mod Normalise;

pub mod Run_Overlay;
