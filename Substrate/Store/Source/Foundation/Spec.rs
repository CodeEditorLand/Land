//! # LibraryStore::Foundation::Spec: what is required of the store itself
//!
//! ## Contract
//!
//! - Each requirement MUST name a subject and a gate and project to
//!   `Substrate/Store/Model/Requirement.md`.
//! - A requirement without a subject or gate MUST be refused by
//!   `Projection::Requirement::Write` and this table; a projection no longer
//!   matching the declaration MUST fail `Build::Model::Check` by name.
//!
//! ## Limits
//!
//! - Helper crates and the build system are dog-fooded by the same loop:
//!   requirement, gate, receipt.
//! - No folklore requirements outside the store.

/// One requirement of the store, declared with its gate.
pub struct Spec {
	pub ID:&'static str,

	pub Subject:&'static str,

	pub Predicate:&'static str,

	pub Expected:&'static str,

	pub Gate:&'static str,
}

#[path = "Spec/All.rs"]
pub mod All;

#[path = "Spec/Record.rs"]
pub mod Record;

#[path = "Spec/Emit.rs"]
pub mod Emit;

use std::path::{Path, PathBuf};

use crate::Build::Model;
use crate::Projection::Requirement;
