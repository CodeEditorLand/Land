//! # Hosted::File::Port::Async: the asynchronous execution facet
//!
//! ## Contract
//!
//! - `Trait::Execute(&self, Request) -> Box_Future<Result<Response, Error>>` is
//!   the asynchronous form of the one typed file-operation contract, with the
//!   same convenience methods as the synchronous `Provider::PortProvider`.
//! - `Adapter::Struct<P>::New(P)` wraps any synchronous
//!   `Provider::PortProvider` (local, virtual or synchronous remote) and runs
//!   each request on Tokio's blocking pool, so asynchronous Element code never
//!   blocks the executor on `std::fs`.
//! - `Transport::Trait` is the asynchronous remote seam and
//!   `Remote::PortRemoteRow::New(Arc<dyn Transport::Trait>)` adapts it to the
//!   asynchronous contract for bridge-backed providers.
//! - `MUST` preserve the typed request, response and error taxonomy; only the
//!   scheduling differs from the synchronous facet.
//!
//! ## Limits
//!
//! - Native targets only (`tokio::task::spawn_blocking`); wasm targets omit
//!   this module.
//! - A blocking-pool join failure is reported as `Error::IO` with an empty path
//!   because no filesystem path was involved in the join itself.

/// A boxed, sendable future used by the asynchronous facet.
pub type Box_Future<'a, Value> =
	Pin<Box<dyn Future<Output = Value> + Send + 'a>>;

/// The asynchronous form of the one typed file-operation contract.
pub trait PortAsync: Send + Sync {
	/// Executes one typed request.
	fn Execute<'a>(
		&'a self,

		Request: Request::PortRequestEnum,
	) -> Box_Future<'a, Result<Response::PortResponseEnum, Error::PortErrorEnum>>;

	/// Reads the whole file as bytes.
	fn Read<'a>(
		&'a self,

		Path: &'a Path,
	) -> Box_Future<'a, Result<Vec<u8>, Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Read(Path.to_path_buf());

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Bytes(Bytes) => Ok(Bytes),

				_ => Err(Unexpected(Kind::PortKindEnum::Read, "bytes")),
			}
		})
	}

	/// Writes bytes directly, creating missing parents.
	fn Write<'a>(
		&'a self,

		Path: &'a Path,

		Bytes: &'a [u8],
	) -> Box_Future<'a, Result<(), Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Write {
			Path: Path.to_path_buf(),

			Bytes: Bytes.to_vec(),
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Written => Ok(()),

				_ => Err(Unexpected(Kind::PortKindEnum::Write, "written")),
			}
		})
	}

	/// Reads metadata for one path.
	fn Stat<'a>(
		&'a self,

		Path: &'a Path,
	) -> Box_Future<'a, Result<Metadata::PortMetadataRow, Error::PortErrorEnum>>
	{
		let Operation = Request::PortRequestEnum::Stat(Path.to_path_buf());

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Metadata(Metadata) => Ok(Metadata),

				_ => Err(Unexpected(Kind::PortKindEnum::Stat, "metadata")),
			}
		})
	}

	/// Reads metadata for one path without following a symbolic link.
	fn Link_Stat<'a>(
		&'a self,

		Path: &'a Path,
	) -> Box_Future<'a, Result<Metadata::PortMetadataRow, Error::PortErrorEnum>>
	{
		let Operation = Request::PortRequestEnum::Link_Stat(Path.to_path_buf());

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Metadata(Metadata) => Ok(Metadata),

				_ => Err(Unexpected(Kind::PortKindEnum::Link_Stat, "metadata")),
			}
		})
	}

	/// Lists the direct entries of a directory.
	fn Read_Directory<'a>(
		&'a self,

		Path: &'a Path,
	) -> Box_Future<'a, Result<Vec<Entry::PortEntryRow>, Error::PortErrorEnum>>
	{
		let Operation =
			Request::PortRequestEnum::Read_Directory(Path.to_path_buf());

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Entries(Entries) => Ok(Entries),

				_ => {
					Err(Unexpected(
						Kind::PortKindEnum::Read_Directory,
						"entries",
					))
				},
			}
		})
	}

	/// Replaces a file atomically.
	fn Atomic_Replace<'a>(
		&'a self,

		Path: &'a Path,

		Bytes: &'a [u8],
	) -> Box_Future<'a, Result<(), Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Atomic_Replace {
			Path: Path.to_path_buf(),

			Bytes: Bytes.to_vec(),
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Written => Ok(()),

				_ => {
					Err(Unexpected(
						Kind::PortKindEnum::Atomic_Replace,
						"written",
					))
				},
			}
		})
	}

	/// Matches paths below `Root` against a `/`-separated glob pattern.
	fn Glob<'a>(
		&'a self,

		Root: &'a Path,

		Pattern: &'a str,
	) -> Box_Future<'a, Result<Vec<PathBuf>, Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Glob {
			Root: Root.to_path_buf(),

			Pattern: Pattern.to_string(),
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Matches(Matches) => Ok(Matches),

				_ => Err(Unexpected(Kind::PortKindEnum::Glob, "matches")),
			}
		})
	}

	/// Resolves a path to its canonical form.
	fn Canonical<'a>(
		&'a self,

		Path: &'a Path,
	) -> Box_Future<'a, Result<PathBuf, Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Canonical(Path.to_path_buf());

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Canonical(Canonical) => {
					Ok(Canonical)
				},

				_ => {
					Err(Unexpected(
						Kind::PortKindEnum::Canonical,
						"canonical path",
					))
				},
			}
		})
	}

	/// Probes whether a path exists.
	fn Exists<'a>(
		&'a self,

		Path: &'a Path,
	) -> Box_Future<'a, Result<bool, Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Exists(Path.to_path_buf());

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Exists(Exists) => Ok(Exists),

				_ => Err(Unexpected(Kind::PortKindEnum::Exists, "existence")),
			}
		})
	}

	/// Creates a directory.
	fn Create_Directory<'a>(
		&'a self,

		Path: &'a Path,

		Recursive: bool,
	) -> Box_Future<'a, Result<(), Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Create_Directory {
			Path: Path.to_path_buf(),

			Recursive,
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Written => Ok(()),

				_ => {
					Err(Unexpected(
						Kind::PortKindEnum::Create_Directory,
						"written",
					))
				},
			}
		})
	}

	/// Deletes a file or directory.
	fn Delete<'a>(
		&'a self,

		Path: &'a Path,

		Recursive: bool,
	) -> Box_Future<'a, Result<(), Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Delete {
			Path: Path.to_path_buf(),

			Recursive,
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Written => Ok(()),

				_ => Err(Unexpected(Kind::PortKindEnum::Delete, "written")),
			}
		})
	}

	/// Renames a file or directory.
	fn Rename<'a>(
		&'a self,

		Source: &'a Path,

		Destination: &'a Path,

		Overwrite: bool,
	) -> Box_Future<'a, Result<(), Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Rename {
			Source: Source.to_path_buf(),

			Destination: Destination.to_path_buf(),

			Overwrite,
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Written => Ok(()),

				_ => Err(Unexpected(Kind::PortKindEnum::Rename, "written")),
			}
		})
	}

	/// Copies a file or directory.
	fn Copy<'a>(
		&'a self,

		Source: &'a Path,

		Destination: &'a Path,

		Overwrite: bool,
	) -> Box_Future<'a, Result<(), Error::PortErrorEnum>> {
		let Operation = Request::PortRequestEnum::Copy {
			Source: Source.to_path_buf(),

			Destination: Destination.to_path_buf(),

			Overwrite,
		};

		Box::pin(async move {
			match self.Execute(Operation).await? {
				Response::PortResponseEnum::Written => Ok(()),

				_ => Err(Unexpected(Kind::PortKindEnum::Copy, "written")),
			}
		})
	}
}

/// The asynchronous adapter over any synchronous provider.
pub struct Adapter<Provider_Type> {
	Inner: Arc<Provider_Type>,
}

impl<Provider_Type> Adapter<Provider_Type>
where
	Provider_Type: Provider::PortProvider + Send + Sync + 'static,
{
	/// Wraps one synchronous provider.
	pub fn New(Inner: Provider_Type) -> Self { Self { Inner: Arc::new(Inner) } }

	/// Wraps one already-shared synchronous provider.
	pub fn From_Arc(Inner: Arc<Provider_Type>) -> Self { Self { Inner } }
}

impl<Provider_Type> PortAsync for Adapter<Provider_Type>
where
	Provider_Type: Provider::PortProvider + Send + Sync + 'static,
{
	fn Execute<'a>(
		&'a self,

		Request: Request::PortRequestEnum,
	) -> Box_Future<'a, Result<Response::PortResponseEnum, Error::PortErrorEnum>>
	{
		let Inner = Arc::clone(&self.Inner);

		Box::pin(async move {
			match tokio::task::spawn_blocking(move || Inner.Execute(Request))
				.await
			{
				Ok(Result) => Result,

				Err(Why) => {
					Err(Error::PortErrorEnum::IO {
						Path: PathBuf::new(),

						Description: format!(
							"blocking file operation failed: {Why}"
						),
					})
				},
			}
		})
	}
}

/// One asynchronous remote transport.
pub trait Transport_Trait: Send + Sync {
	/// Executes one typed request against the remote provider.
	fn Execute<'a>(
		&'a self,

		Request: Request::PortRequestEnum,
	) -> Box_Future<'a, Result<Response::PortResponseEnum, Error::PortErrorEnum>>;
}

/// The asynchronous remote adapter.
pub struct Remote {
	Transport: Arc<dyn Transport_Trait>,
}

impl Remote {
	/// Builds an asynchronous remote adapter over one transport.
	pub fn New(Transport: Arc<dyn Transport_Trait>) -> Self {
		Self { Transport }
	}
}

impl PortAsync for Remote {
	fn Execute<'a>(
		&'a self,

		Request: Request::PortRequestEnum,
	) -> Box_Future<'a, Result<Response::PortResponseEnum, Error::PortErrorEnum>>
	{
		self.Transport.Execute(Request)
	}
}

fn Unexpected(
	Operation: Kind::PortKindEnum,

	Expected: &'static str,
) -> Error::PortErrorEnum {
	Error::PortErrorEnum::Unexpected_Response { Operation, Expected }
}

use std::{
	future::Future,
	path::{Path, PathBuf},
	pin::Pin,
	sync::Arc,
};

use super::{Entry, Error, Kind, Metadata, Provider, Request, Response};
