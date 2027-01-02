//! # Hosted::File::Port::Local: the local-disk adapter
//!
//! ## Contract
//!
//! - `PortLocal` implements `Provider::PortProvider` over the local filesystem
//!   using `std::fs` for every operation.
//! - `Atomic_Replace` delegates to `Hosted::File::Writes::WriteAtomicBytes::Fn`, so the
//!   shared sibling-temporary-and-rename writer is the one atomic replace
//!   implementation for every Element.
//! - `Canonical` delegates to `Hosted::File::Reads::Canonical::Resolve`, so the shared
//!   Windows verbatim-prefix simplification applies to every caller.
//! - `Read` refuses a directory with `Is_A_Directory`; `Stat` follows symbolic
//!   links for `Kind`/`Size` and reports `Symlink` separately; `Read_Directory`
//!   reports each entry without following links and sorts by name; `Glob` walks
//!   recursively with `Hosted::Walk::Files` and matches through
//!   `Hosted::Glob::Match_Segments`.
//! - Every OS failure is mapped through `Error::From_IO` with the operation
//!   kind, preserving the stable error-taxonomy code.
//!
//! ## Limits
//!
//! - `Write` is a direct write (no temporary); callers that need atomic
//!   replacement use `Atomic_Replace`.
//! - `Rename` relies on the OS rename semantics for an existing destination;
//!   `Overwrite` only guards a destination that must not be replaced.
//! - `Copy` follows symbolic links for files and copies a directory tree
//!   iteratively; it does not preserve ACLs or timestamps beyond
//!   `std::fs::copy`.

/// The local-disk adapter.
#[derive(Clone, Copy, Debug, Default)]
pub struct PortLocal;

impl PortLocal {
	/// Builds the local-disk adapter.
	pub const fn New() -> Self { Self }
}

impl Provider::PortProvider for PortLocal {
	fn Execute(
		&self,

		Operation: Request::PortRequestEnum,
	) -> Result<Response::PortResponseEnum, Error::PortErrorEnum> {
		match Operation {
			Request::PortRequestEnum::Read(Path) => {
				let Metadata = std::fs::metadata(&Path).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Read,
					)
				})?;

				if Metadata.is_dir() {
					return Err(Error::PortErrorEnum::Is_A_Directory(Path));
				}

				let Bytes = std::fs::read(&Path).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Read,
					)
				})?;

				Ok(Response::PortResponseEnum::Bytes(Bytes))
			},

			Request::PortRequestEnum::Write { Path, Bytes } => {
				Create_Parent(&Path, Kind::PortKindEnum::Write)?;

				std::fs::write(&Path, &Bytes).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Write,
					)
				})?;

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Stat(Path) => {
				let Followed = std::fs::metadata(&Path).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Stat,
					)
				})?;

				let Symlink = std::fs::symlink_metadata(&Path)
					.map(|Each| Each.file_type().is_symlink())
					.map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Stat,
						)
					})?;

				Ok(Response::PortResponseEnum::Metadata(
					Metadata::PortMetadataRow::From_Std(&Followed, Symlink),
				))
			},

			Request::PortRequestEnum::Link_Stat(Path) => {
				let Link =
					std::fs::symlink_metadata(&Path).map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Link_Stat,
						)
					})?;

				let Symlink = Link.file_type().is_symlink();

				Ok(Response::PortResponseEnum::Metadata(
					Metadata::PortMetadataRow::From_Std(&Link, Symlink),
				))
			},

			Request::PortRequestEnum::Read_Directory(Path) => {
				let Metadata = std::fs::metadata(&Path).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Read_Directory,
					)
				})?;

				if !Metadata.is_dir() {
					return Err(Error::PortErrorEnum::Not_A_Directory(Path));
				}

				let Iterator = std::fs::read_dir(&Path).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Read_Directory,
					)
				})?;

				let mut Entries: Vec<Entry::PortEntryRow> = Vec::new();

				for Each in Iterator {
					let Each = Each.map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Read_Directory,
						)
					})?;

					let Kind = Each
						.file_type()
						.map(|Type| {
							Entry_Kind::PortEntry_Kind::From_File_Type(&Type)
						})
						.unwrap_or(Entry_Kind::PortEntry_Kind::Unknown);

					Entries.push(Entry::PortEntryRow {
						Name: Each.file_name().to_string_lossy().into_owned(),

						Kind,
					});
				}

				Entries.sort_by(|A, B| A.Name.cmp(&B.Name));

				Ok(Response::PortResponseEnum::Entries(Entries))
			},

			Request::PortRequestEnum::Atomic_Replace { Path, Bytes } => {
				super::super::Writes::WriteAtomicBytes::Fn(&Path, &Bytes).map_err(
					|Description| {
						Error::PortErrorEnum::IO {
							Path: Path.clone(),
							Description,
						}
					},
				)?;

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Glob { Root, Pattern } => {
				let Metadata = std::fs::metadata(&Root).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Root,
						Kind::PortKindEnum::Glob,
					)
				})?;

				if !Metadata.is_dir() {
					return Err(Error::PortErrorEnum::Not_A_Directory(Root));
				}

				let Pattern_Segments: Vec<&str> = Pattern
					.split('/')
					.filter(|Each| !Each.is_empty())
					.collect();

				let Files = crate::Walk::Files::Fn(&Root, None);

				// Each walked file's relative-segment match is independent;
				// match concurrently on the shared Hosted Rayon pool (wasm
				// sequential) and sort below as before.
				let Match_One =
					|File: &std::path::PathBuf| -> Option<std::path::PathBuf> {
						let Relative = File.strip_prefix(&Root).ok()?;

						let Text =
							Relative.to_string_lossy().replace('\\', "/");

						let Segments: Vec<&str> = Text
							.split('/')
							.filter(|Each| !Each.is_empty())
							.collect();

						match crate::Glob::Match_Segments::Fn(
							&Pattern_Segments,
							&Segments,
						) {
							true => Some(File.clone()),

							false => None,
						}
					};

				#[cfg(not(target_family = "wasm"))]
				let Matches: Vec<std::path::PathBuf> =
					crate::Execution::Rayon::Map(&Files, |File| {
						Match_One(File)
					})
					.into_iter()
					.flatten()
					.collect();

				#[cfg(target_family = "wasm")]
				let Matches: Vec<std::path::PathBuf> =
					Files.iter().filter_map(|File| Match_One(File)).collect();

				let mut Matches = Matches;

				Matches.sort();

				Ok(Response::PortResponseEnum::Matches(Matches))
			},

			Request::PortRequestEnum::Canonical(Path) => {
				let Canonical = super::super::Reads::Canonical::Resolve(&Path)
					.map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Canonical,
						)
					})?;

				Ok(Response::PortResponseEnum::Canonical(Canonical))
			},

			Request::PortRequestEnum::Exists(Path) => {
				let Exists = Path.try_exists().map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Path,
						Kind::PortKindEnum::Exists,
					)
				})?;

				Ok(Response::PortResponseEnum::Exists(Exists))
			},

			Request::PortRequestEnum::Create_Directory { Path, Recursive } => {
				if Recursive {
					std::fs::create_dir_all(&Path).map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Create_Directory,
						)
					})?;
				} else {
					std::fs::create_dir(&Path).map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Create_Directory,
						)
					})?;
				}

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Delete { Path, Recursive } => {
				let Metadata =
					std::fs::symlink_metadata(&Path).map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Delete,
						)
					})?;

				if Metadata.is_dir() {
					if Recursive {
						std::fs::remove_dir_all(&Path).map_err(|Error| {
							Error::PortErrorEnum::From_IO(
								&Error,
								&Path,
								Kind::PortKindEnum::Delete,
							)
						})?;
					} else {
						std::fs::remove_dir(&Path).map_err(|Error| {
							Error::PortErrorEnum::From_IO(
								&Error,
								&Path,
								Kind::PortKindEnum::Delete,
							)
						})?;
					}
				} else {
					std::fs::remove_file(&Path).map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Path,
							Kind::PortKindEnum::Delete,
						)
					})?;
				}

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Rename {
				Source,

				Destination,

				Overwrite,
			} => {
				if !Overwrite && std::fs::symlink_metadata(&Destination).is_ok()
				{
					return Err(Error::PortErrorEnum::Already_Exists(
						Destination,
					));
				}

				std::fs::rename(&Source, &Destination).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Source,
						Kind::PortKindEnum::Rename,
					)
				})?;

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Copy {
				Source,

				Destination,

				Overwrite,
			} => {
				if !Overwrite && std::fs::symlink_metadata(&Destination).is_ok()
				{
					return Err(Error::PortErrorEnum::Already_Exists(
						Destination,
					));
				}

				let Metadata = std::fs::metadata(&Source).map_err(|Error| {
					Error::PortErrorEnum::From_IO(
						&Error,
						&Source,
						Kind::PortKindEnum::Copy,
					)
				})?;

				Create_Parent(&Destination, Kind::PortKindEnum::Copy)?;

				if Metadata.is_dir() {
					Copy_Directory(&Source, &Destination, Overwrite)?;
				} else {
					std::fs::copy(&Source, &Destination).map_err(|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Source,
							Kind::PortKindEnum::Copy,
						)
					})?;
				}

				Ok(Response::PortResponseEnum::Written)
			},
		}
	}
}

fn Create_Parent(
	Path: &Path,

	Operation: Kind::PortKindEnum,
) -> Result<(), Error::PortErrorEnum> {
	if let Some(Parent) = Path.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				Error::PortErrorEnum::From_IO(&Error, Parent, Operation)
			})?;
		}
	}

	Ok(())
}

fn Copy_Directory(
	Source: &Path,

	Destination: &Path,

	Overwrite: bool,
) -> Result<(), Error::PortErrorEnum> {
	if !Destination.exists() {
		std::fs::create_dir(Destination).map_err(|Error| {
			Error::PortErrorEnum::From_IO(
				&Error,
				Destination,
				Kind::PortKindEnum::Copy,
			)
		})?;
	}

	let mut Stack: Vec<(PathBuf, PathBuf)> =
		vec![(Source.to_path_buf(), Destination.to_path_buf())];

	while let Some((Source_Directory, Destination_Directory)) = Stack.pop() {
		let Iterator =
			std::fs::read_dir(&Source_Directory).map_err(|Error| {
				Error::PortErrorEnum::From_IO(
					&Error,
					&Source_Directory,
					Kind::PortKindEnum::Copy,
				)
			})?;

		for Each in Iterator {
			let Each = Each.map_err(|Error| {
				Error::PortErrorEnum::From_IO(
					&Error,
					&Source_Directory,
					Kind::PortKindEnum::Copy,
				)
			})?;

			let Name = Each.file_name();

			let Source_Path = Source_Directory.join(&Name);

			let Destination_Path = Destination_Directory.join(&Name);

			let File_Type = Each.file_type().map_err(|Error| {
				Error::PortErrorEnum::From_IO(
					&Error,
					&Source_Path,
					Kind::PortKindEnum::Copy,
				)
			})?;

			if File_Type.is_dir() {
				if !Destination_Path.exists() {
					std::fs::create_dir(&Destination_Path).map_err(
						|Error| {
							Error::PortErrorEnum::From_IO(
								&Error,
								&Destination_Path,
								Kind::PortKindEnum::Copy,
							)
						},
					)?;
				}

				Stack.push((Source_Path, Destination_Path));
			} else {
				if !Overwrite && Destination_Path.exists() {
					return Err(Error::PortErrorEnum::Already_Exists(
						Destination_Path,
					));
				}

				std::fs::copy(&Source_Path, &Destination_Path).map_err(
					|Error| {
						Error::PortErrorEnum::From_IO(
							&Error,
							&Source_Path,
							Kind::PortKindEnum::Copy,
						)
					},
				)?;
			}
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use super::{
	Entry,
	Entry_Kind,
	Error,
	Kind,
	Metadata,
	Provider,
	Request,
	Response,
};
