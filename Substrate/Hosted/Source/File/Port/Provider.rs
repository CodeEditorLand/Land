//! # Hosted::File::Port::Provider: the one typed file-operation contract
//!
//! ## Contract
//!
//! - `Trait` declares `Execute(&self, Request) -> Result<Response, Error>` and
//!   typed convenience methods for every operation (`Read`, `Write`, `Stat`,
//!   `Read_Directory`, `Atomic_Replace`, `Glob`, `Canonical`, `Exists`,
//!   `Create_Directory`, `Delete`, `Rename`, `Copy`).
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
pub trait Trait {

	/// Executes one typed request.
	fn Execute(
		&self,

		Request:Request::Enum,
	) -> Result<Response::Enum, Error::Enum>;

	/// Reads the whole file as bytes.
	fn Read(&self, Path:&Path) -> Result<Vec<u8>, Error::Enum> {
		match self.Execute(Request::Enum::Read(Path.to_path_buf()))? {
			Response::Enum::Bytes(Bytes) => Ok(Bytes),

			_ => Err(Unexpected(Kind::Enum::Read, "bytes")),
		}
	}

	/// Writes bytes directly, creating missing parents.
	fn Write(&self, Path:&Path, Bytes:&[u8]) -> Result<(), Error::Enum> {
		match self.Execute(Request::Enum::Write {
			Path:Path.to_path_buf(),

			Bytes:Bytes.to_vec(),
		})? {
			Response::Enum::Written => Ok(()),

			_ => Err(Unexpected(Kind::Enum::Write, "written")),
		}
	}

	/// Reads metadata for one path.
	fn Stat(&self, Path:&Path) -> Result<Metadata::Struct, Error::Enum> {
		match self.Execute(Request::Enum::Stat(Path.to_path_buf()))? {
			Response::Enum::Metadata(Metadata) => Ok(Metadata),

			_ => Err(Unexpected(Kind::Enum::Stat, "metadata")),
		}
	}

	/// Reads metadata for one path without following a symbolic link.
	fn Link_Stat(&self, Path:&Path) -> Result<Metadata::Struct, Error::Enum> {
		match self.Execute(Request::Enum::Link_Stat(Path.to_path_buf()))? {
			Response::Enum::Metadata(Metadata) => Ok(Metadata),

			_ => Err(Unexpected(Kind::Enum::Link_Stat, "metadata")),
		}
	}

	/// Lists the direct entries of a directory.
	fn Read_Directory(
		&self,

		Path:&Path,
	) -> Result<Vec<Entry::Struct>, Error::Enum> {
		match self.Execute(Request::Enum::Read_Directory(Path.to_path_buf()))? {
			Response::Enum::Entries(Entries) => Ok(Entries),

			_ => Err(Unexpected(Kind::Enum::Read_Directory, "entries")),
		}
	}

	/// Replaces a file atomically.
	fn Atomic_Replace(
		&self,

		Path:&Path,

		Bytes:&[u8],
	) -> Result<(), Error::Enum> {
		match self.Execute(Request::Enum::Atomic_Replace {
			Path:Path.to_path_buf(),

			Bytes:Bytes.to_vec(),
		})? {
			Response::Enum::Written => Ok(()),

			_ => Err(Unexpected(Kind::Enum::Atomic_Replace, "written")),
		}
	}

	/// Matches paths below `Root` against a `/`-separated glob pattern.
	fn Glob(
		&self,

		Root:&Path,

		Pattern:&str,
	) -> Result<Vec<PathBuf>, Error::Enum> {
		match self.Execute(Request::Enum::Glob {
			Root:Root.to_path_buf(),

			Pattern:Pattern.to_string(),
		})? {
			Response::Enum::Matches(Matches) => Ok(Matches),

			_ => Err(Unexpected(Kind::Enum::Glob, "matches")),
		}
	}

	/// Resolves a path to its canonical form.
	fn Canonical(&self, Path:&Path) -> Result<PathBuf, Error::Enum> {
		match self.Execute(Request::Enum::Canonical(Path.to_path_buf()))? {
			Response::Enum::Canonical(Canonical) => Ok(Canonical),

			_ => Err(Unexpected(Kind::Enum::Canonical, "canonical path")),
		}
	}

	/// Probes whether a path exists.
	fn Exists(&self, Path:&Path) -> Result<bool, Error::Enum> {
		match self.Execute(Request::Enum::Exists(Path.to_path_buf()))? {
			Response::Enum::Exists(Exists) => Ok(Exists),

			_ => Err(Unexpected(Kind::Enum::Exists, "existence")),
		}
	}

	/// Creates a directory.
	fn Create_Directory(
		&self,

		Path:&Path,

		Recursive:bool,
	) -> Result<(), Error::Enum> {
		match self.Execute(Request::Enum::Create_Directory {
			Path:Path.to_path_buf(),

			Recursive,
		})? {
			Response::Enum::Written => Ok(()),

			_ => Err(Unexpected(Kind::Enum::Create_Directory, "written")),
		}
	}

	/// Deletes a file or directory.
	fn Delete(&self, Path:&Path, Recursive:bool) -> Result<(), Error::Enum> {
		match self.Execute(Request::Enum::Delete {
			Path:Path.to_path_buf(),

			Recursive,
		})? {
			Response::Enum::Written => Ok(()),

			_ => Err(Unexpected(Kind::Enum::Delete, "written")),
		}
	}

	/// Renames a file or directory.
	fn Rename(
		&self,

		Source:&Path,

		Destination:&Path,

		Overwrite:bool,
	) -> Result<(), Error::Enum> {
		match self.Execute(Request::Enum::Rename {
			Source:Source.to_path_buf(),

			Destination:Destination.to_path_buf(),

			Overwrite,
		})? {
			Response::Enum::Written => Ok(()),

			_ => Err(Unexpected(Kind::Enum::Rename, "written")),
		}
	}

	/// Copies a file or directory.
	fn Copy(
		&self,

		Source:&Path,

		Destination:&Path,

		Overwrite:bool,
	) -> Result<(), Error::Enum> {
		match self.Execute(Request::Enum::Copy {
			Source:Source.to_path_buf(),

			Destination:Destination.to_path_buf(),

			Overwrite,
		})? {
			Response::Enum::Written => Ok(()),

			_ => Err(Unexpected(Kind::Enum::Copy, "written")),
		}
	}
}

fn Unexpected(Operation:Kind::Enum, Expected:&'static str) -> Error::Enum {

	Error::Enum::Unexpected_Response { Operation, Expected }
}

use std::path::{Path, PathBuf};

use super::{Entry, Error, Kind, Metadata, Request, Response};
