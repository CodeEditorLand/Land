//! # Constructive::Requirement: the declared build invariants and their projection
//!
//! ## Contract
//!
//! - `Declaration::Records::Fn()` MUST declare every build invariant with a
//!   subject and a gate, projected to
//!   `Substrate/Constructive/Model/Requirement.md`.
//! - A requirement without a subject or a gate MUST be refused by the
//!   declaration (`Declaration::Validate::Fn`, run by `Emit::Fn`).
//! - A stale projection MUST fail the gate when the committed file no longer
//!   matches.
//!
//! ## Limits
//!
//! - Declaration and projection only; it does not run builds or cache state.
//! - Gate execution belongs to the build system and `Maintain`.

pub mod Declaration;

pub mod Emit;

pub mod Binary;

#[cfg(test)]
mod Requirements_Test;
