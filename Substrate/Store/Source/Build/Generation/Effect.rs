//! # LibraryStore::Build::Generation::Effect: the pure generation effect vocabulary
//!
//! ## Contract
//!
//! - `GenerationEffect`: the closed generation effect set: `Write { Path,
//!   Bytes, Producer }`, `Delete { Path }`, `Record { Receipt, Produced_By }`
//!   and `Watch { Path }`.
//! - `Text() -> &'static str`: the canonical effect name for a receipt or log.
//! - `Path() -> Option<&str>`: the path an effect touches, when it touches one.
//! - `Apply::Fn`: the interpreter maps each effect to the caller's single write
//!   `Stage`, a `Receipt` row, or a watch intent; a dry run never writes,
//!   deletes or records.
//! - `MUST` stay a pure value: no filesystem, parser, async runtime or Element
//!   dependency (mechanism: only owned data and pure accessors).
//! - Refuses an empty `Write` path, `Delete` path or `Watch` path in `Validate`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not execute an effect itself; `Effect::Apply::Fn` owns the
//!   interpreter and the caller's `Stage` owns the write and delete calls.
//! - Does not stamp provenance; `Producer` travels with `Write` so the
//!   interpreter's stage stamps it through `Eliminate::Stage::Emit`.
//! - `Record` names an external receipt store; this enum does not open it.
//!
//! Because: a generator that returns an effect value can be run through the
//! same store/machine/effect path as every other lifecycle, and a dry run is
//! just an interpreter that records without writing.

pub mod Apply;

/// One pure generation effect intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationEffect {
	/// Write the bytes at the path with the producer's provenance.
	Write {
		/// The output path relative to the Land root.
		Path: String,

		/// The rendered bytes.
		Bytes: Vec<u8>,

		/// The provenance producer.
		Producer: String,
	},

	/// Delete the file at the path.
	Delete {
		/// The path relative to the Land root.
		Path: String,
	},

	/// Record a receipt for a generation run.
	Record {
		/// The receipt identity.
		Receipt: String,

		/// The producer the receipt names.
		Produced_By: String,
	},

	/// Watch the path for drift.
	Watch {
		/// The path relative to the Land root.
		Path: String,
	},
}

pub mod Text;

pub mod Path;

pub mod Validate;
