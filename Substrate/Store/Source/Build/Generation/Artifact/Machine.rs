//! # LibraryStore::Build::Generation::Artifact::Machine: one generic artifact generation run

/// One generic artifact generation run.
pub struct ArtifactMachine<K: Kind_Trait> {
	/// The current authored lifecycle state.
	pub State: String,

	/// The artifact kind.
	pub Kind: K,

	/// The planned artifact, after `Plan`.
	pub Plan: Option<K::Plan>,

	/// The derived model, after `Model`.
	pub Model: Option<String>,

	/// The text currently on disk (or the empty string for a new file).
	pub Current: String,

	/// The rendered text, after `Render`.
	pub Rendered: String,

	/// Whether `Rendered` differs from `Current`.
	pub Changed: bool,

	/// The authored `Generation` machine rows.
	pub Rows: Vec<crate::Lifecycle::Machine::Type>,
}

pub mod New;

pub mod Plan;

pub mod Model;

pub mod Render;

pub mod Verify;

pub mod Commit;

pub mod Verify_Write;

pub mod Advance;

pub mod Advance_From;

use super::{Kind::ArtifactKindTrait as Kind_Trait, *};
