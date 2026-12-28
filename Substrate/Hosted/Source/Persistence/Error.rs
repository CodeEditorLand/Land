//! # Hosted::Persistence::Error: typed persistence failures

/// Failure returned by a `Hosted::Persistence` operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {

	/// A filesystem read, directory creation, temporary write or rename failed.
	FileSystemIO {
		/// Human-readable operation and OS error.
		Description:String,

		/// Path whose operation failed.
		Path:PathBuf,
	},

	/// The persisted bytes were not a valid JSON record or could not be
	/// encoded.
	Serialization {
		/// Human-readable parse or encode error.
		Description:String,

		/// Path of the record being decoded or encoded.
		Path:PathBuf,
	},

	/// A store for the same path was already opened with a different schema.
	SchemaMismatch {
		/// Shared path.
		Path:PathBuf,

		/// Schema requested by the caller.
		Expected:String,

		/// Schema already bound to the live store.
		Actual:String,
	},

	/// The envelope carries a persistence format marker other than `Format`.
	UnsupportedFormat {
		/// Shared path.
		Path:PathBuf,

		/// Format marker found on disk.
		Format:String,
	},

	/// The envelope carries a version newer than `CurrentVersion`.
	UnsupportedVersion {
		/// Shared path.
		Path:PathBuf,

		/// Version found on disk.
		Version:u32,
	},

	/// No migration is registered for the next step.
	Migration {
		/// Version being migrated from.
		From:u32,

		/// Version the migration would have produced.
		To:u32,

		/// Explanation of the missing step.
		Description:String,
	},

	/// The record entries violate the declared domain schema.
	Validation {
		/// Path of the record.
		Path:PathBuf,

		/// Domain schema identifier.
		Schema:String,

		/// Human-readable validation failure.
		Description:String,
	},

	/// The requested schema identifier is empty.
	InvalidSchema {
		/// Path the store was opened for.
		Path:PathBuf,
	},
}

impl std::fmt::Display for Error {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Error::FileSystemIO { Description, Path } => {
				write!(Formatter, "{}: {}", Path.display(), Description)
			},

			Error::Serialization { Description, Path } => {
				write!(Formatter, "{}: {}", Path.display(), Description)
			},

			Error::SchemaMismatch { Path, Expected, Actual } => {
				write!(
					Formatter,

					"{}: schema mismatch: expected '{}', live store is '{}'",

					Path.display(),

					Expected,

					Actual
				)
			},

			Error::UnsupportedFormat { Path, Format } => {
				write!(
					Formatter,

					"{}: unsupported persistence format '{}'",

					Path.display(),

					Format
				)
			},

			Error::UnsupportedVersion { Path, Version } => {
				write!(
					Formatter,

					"{}: unsupported persistence version {}",

					Path.display(),

					Version
				)
			},

			Error::Migration { From, To, Description } => {
				write!(
					Formatter,

					"migration {} -> {} failed: {}",

					From, To, Description
				)
			},

			Error::Validation { Path, Schema, Description } => {
				write!(
					Formatter,

					"{}: persisted '{}' record is invalid: {}",

					Path.display(),

					Schema,

					Description
				)
			},

			Error::InvalidSchema { Path } => {
				write!(
					Formatter,

					"{}: schema identifier is empty",

					Path.display()
				)
			},
		}
	}
}

impl std::error::Error for Error {}

use std::path::PathBuf;
