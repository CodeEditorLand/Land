//! # Eliminate::Stage: the emitter-facing stages
//!
//! ## Contract
//!
//! - `Emit::Write`/`Emit::Write_Checked::Fn`: the one write stage; inline,
//!   format, type-check `.ts` through the shared tsrs gate and write only when
//!   the bytes changed.
//! - `Source::Fn`/`Source::Checked::Fn`: the one inliner entry point by file
//!   extension.
//! - `TypeScript::Fn::Fn`/`TypeScript::Checked::Fn`: the script inliner with
//!   the OXC parse and optional tsrs error-count guard.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.

pub mod Emit;

pub mod Source;

pub mod TypeScript;
