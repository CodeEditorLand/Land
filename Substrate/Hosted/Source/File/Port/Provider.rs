//! # Hosted::File::Port::Provider: the one typed file-operation contract
//!
//! ## Contract
//!
//! - `PortProvider` declares `Execute(&self, Request) -> Result<Response,
//!   Error>` and typed convenience methods for every operation (`Read`,
//!   `Write`, `Stat`, `Read_Directory`, `Atomic_Replace`, `Glob`, `Canonical`,
//!   `Exists`, `Create_Directory`, `Delete`, `Rename`, `Copy`).
//! - The convenience methods decode the response shape and return
//!   `Error::Unexpected_Response` when an adapter returns the wrong shape.
//! - Every adapter (`Local`, `Virtual`, `Remote`) implements this one trait;
//!   consumers choose an adapter and call the same typed contract.
//! - `MUST NOT` add a second trait for another adapter family.
//!
//! ## Limits
//!
//! - Synchronous contract: asynchronous callers use `Port::Async::Provider`
//!   (`Async_Adapter` over a synchronous provider or an asynchronous remote
//!   transport).

/// The one typed file-operation contract.
pub trait PortProvider {
	/// Executes one typed request.
	fn Execute(
		&self,

		Request: Request::PortRequestEnum,
	) -> Result<Response::PortResponseEnum, Error::PortErrorEnum>;

	/// Reads the whole file as bytes.
	fn Read(&self, Path: &Path) -> Result<Vec<u8>, Error::PortErrorEnum> {
		match self
			.Execute(Request::PortRequestEnum::Read(Path.to_path_buf()))?
		{
			Response::PortResponseEnum::Bytes(Bytes) => Ok(Bytes),

			_ => Err(Unexpected(Kind::PortKindEnum::Read, "bytes")),
		}
	}

	/// Writes bytes directly, creating missing parents.
	fn Write(
		&self,

		Path: &Path,

		Bytes: &[u8],
	) -> Result<(), Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Write {
			Path: Path.to_path_buf(),

			Bytes: Bytes.to_vec(),
		})? {
			Response::PortResponseEnum::Written => Ok(()),

			_ => Err(Unexpected(Kind::PortKindEnum::Write, "written")),
		}
	}

	/// Reads metadata for one path.
	fn Stat(
		&self,

		Path: &Path,
	) -> Result<Metadata::PortMetadataRow, Error::PortErrorEnum> {
		match self
			.Execute(Request::PortRequestEnum::Stat(Path.to_path_buf()))?
		{
			Response::PortResponseEnum::Metadata(Metadata) => Ok(Metadata),

			_ => Err(Unexpected(Kind::PortKindEnum::Stat, "metadata")),
		}
	}

	/// Reads metadata for one path without following a symbolic link.
	fn Link_Stat(
		&self,

		Path: &Path,
	) -> Result<Metadata::PortMetadataRow, Error::PortErrorEnum> {
		match self
			.Execute(Request::PortRequestEnum::Link_Stat(Path.to_path_buf()))?
		{
			Response::PortResponseEnum::Metadata(Metadata) => Ok(Metadata),

			_ => Err(Unexpected(Kind::PortKindEnum::Link_Stat, "metadata")),
		}
	}

	/// Lists the direct entries of a directory.
	fn Read_Directory(
		&self,

		Path: &Path,
	) -> Result<Vec<Entry::PortEntryRow>, Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Read_Directory(
			Path.to_path_buf(),
		))? {
			Response::PortResponseEnum::Entries(Entries) => Ok(Entries),

			_ => Err(Unexpected(Kind::PortKindEnum::Read_Directory, "entries")),
		}
	}

	/// Replaces a file atomically.
	fn Atomic_Replace(
		&self,

		Path: &Path,

		Bytes: &[u8],
	) -> Result<(), Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Atomic_Replace {
			Path: Path.to_path_buf(),

			Bytes: Bytes.to_vec(),
		})? {
			Response::PortResponseEnum::Written => Ok(()),

			_ => Err(Unexpected(Kind::PortKindEnum::Atomic_Replace, "written")),
		}
	}

	/// Matches paths below `Root` against a `/`-separated glob pattern.
	fn Glob(
		&self,

		Root: &Path,

		Pattern: &str,
	) -> Result<Vec<PathBuf>, Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Glob {
			Root: Root.to_path_buf(),

			Pattern: Pattern.to_string(),
		})? {
			Response::PortResponseEnum::Matches(Matches) => Ok(Matches),

			_ => Err(Unexpected(Kind::PortKindEnum::Glob, "matches")),
		}
	}

	/// Resolves a path to its canonical form.
	fn Canonical(&self, Path: &Path) -> Result<PathBuf, Error::PortErrorEnum> {
		match self
			.Execute(Request::PortRequestEnum::Canonical(Path.to_path_buf()))?
		{
			Response::PortResponseEnum::Canonical(Canonical) => Ok(Canonical),

			_ => {
				Err(Unexpected(Kind::PortKindEnum::Canonical, "canonical path"))
			},
		}
	}

	/// Probes whether a path exists.
	fn Exists(&self, Path: &Path) -> Result<bool, Error::PortErrorEnum> {
		match self
			.Execute(Request::PortRequestEnum::Exists(Path.to_path_buf()))?
		{
			Response::PortResponseEnum::Exists(Exists) => Ok(Exists),

			_ => Err(Unexpected(Kind::PortKindEnum::Exists, "existence")),
		}
	}

	/// Creates a directory.
	fn Create_Directory(
		&self,

		Path: &Path,

		Recursive: bool,
	) -> Result<(), Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Create_Directory {
			Path: Path.to_path_buf(),

			Recursive,
		})? {
			Response::PortResponseEnum::Written => Ok(()),

			_ => {
				Err(Unexpected(Kind::PortKindEnum::Create_Directory, "written"))
			},
		}
	}

	/// Deletes a file or directory.
	fn Delete(
		&self,

		Path: &Path,

		Recursive: bool,
	) -> Result<(), Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Delete {
			Path: Path.to_path_buf(),

			Recursive,
		})? {
			Response::PortResponseEnum::Written => Ok(()),

			_ => Err(Unexpected(Kind::PortKindEnum::Delete, "written")),
		}
	}

	/// Renames a file or directory.
	fn Rename(
		&self,

		Source: &Path,

		Destination: &Path,

		Overwrite: bool,
	) -> Result<(), Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Rename {
			Source: Source.to_path_buf(),

			Destination: Destination.to_path_buf(),

			Overwrite,
		})? {
			Response::PortResponseEnum::Written => Ok(()),

			_ => Err(Unexpected(Kind::PortKindEnum::Rename, "written")),
		}
	}

	/// Copies a file or directory.
	fn Copy(
		&self,

		Source: &Path,

		Destination: &Path,

		Overwrite: bool,
	) -> Result<(), Error::PortErrorEnum> {
		match self.Execute(Request::PortRequestEnum::Copy {
			Source: Source.to_path_buf(),

			Destination: Destination.to_path_buf(),

			Overwrite,
		})? {
			Response::PortResponseEnum::Written => Ok(()),

			_ => Err(Unexpected(Kind::PortKindEnum::Copy, "written")),
		}
	}
}

fn Unexpected(
	Operation: Kind::PortKindEnum,

	Expected: &'static str,
) -> Error::PortErrorEnum {
	Error::PortErrorEnum::Unexpected_Response { Operation, Expected }
}

use std::path::{Path, PathBuf};

use super::{Entry, Error, Kind, Metadata, Request, Response};
