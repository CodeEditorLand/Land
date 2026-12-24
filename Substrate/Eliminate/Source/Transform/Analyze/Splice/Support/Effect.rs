//! # Eliminate::Transform::Analyze::Splice::Support::Effect: effect-position helpers
//!
//! ## Contract
//!
//! - Declares `Before`, `Effectful`, `Effects`, `First`, `MacroAllowed`,
//!   `MethodChain` and `Temporary`; each child owns one effect concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Before;

pub(in super::super) mod Effectful;

pub(in super::super) mod Effects;

pub(in super::super) mod First;

pub(in super::super) mod MacroAllowed;

pub(in super::super) mod MethodChain;

pub(in super::super) mod Temporary;
