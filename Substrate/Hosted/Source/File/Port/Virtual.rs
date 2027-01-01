//! # Hosted::File::Port::Virtual: the in-memory adapter
//!
//! ## Contract
//!
//! - `PortVirtual` implements `Provider::PortProvider` over an in-memory tree
//!   of files and directories protected by a `RwLock`.
//! - Paths are normalized lexically to `/`-separated rootless keys; `..`
//!   segments are refused with `Invalid_Path`, `.` and empty segments are
//!   dropped, and the empty path is the virtual root.
//! - Directories are implicit for every ancestor of a file and explicit when
//!   created through `Create_Directory`; `Read_Directory` lists the direct
//!   children sorted by name.
//! - `Atomic_Replace` has the same observable result as `Write` because an
//!   in-memory replacement cannot be observed half-written.
//! - `Glob` matches virtual file keys below `Root` through the same
//!   `Hosted::Glob::Match_Segments` matcher as the local adapter.
//!
//! ## Limits
//!
//! - No timestamps, permissions or symlinks; `Stat` reports `None` times and
//!   `Symlink: false`.
//! - Not persistent; a new `PortVirtual` starts empty.

#[derive(Default)]
struct State {
	Files: BBTreeMap<PathBuf, Vec<u8>>,

	Directories: BBTreeSet<PathBuf>,
}

/// The in-memory adapter.
#[derive(Default)]
pub struct PortVirtual {
	State: RwLock<State>,
}

impl PortVirtual {
	/// Builds an empty in-memory adapter.
	pub fn New() -> Self { Self::default() }

	/// Drops every file and directory.
	pub fn Clear(&self) {
		let mut State = Lock_Write(&self.State);

		State.Files.clear();

		State.Directories.clear();
	}

	/// The number of stored files.
	pub fn File_Count(&self) -> usize { Lock_Read(&self.State).Files.len() }
}

impl Provider::PortProvider for PortVirtual {
	fn Execute(
		&self,

		Operation: Request::PortRequestEnum,
	) -> Result<Response::PortResponseEnum, Error::PortErrorEnum> {
		match Operation {
			Request::PortRequestEnum::Read(Path) => {
				let Path = Normalize(&Path)?;

				let State = Lock_Read(&self.State);

				if let Some(Bytes) = State.Files.get(&Path) {
					return Ok(Response::PortResponseEnum::Bytes(
						Bytes.clone(),
					));
				}

				if Is_Directory(&State, &Path) {
					return Err(Error::PortErrorEnum::Is_A_Directory(Path));
				}

				Err(Error::PortErrorEnum::Not_Found(Path))
			},

			Request::PortRequestEnum::Write { Path, Bytes } => {
				let Path = Normalize(&Path)?;

				if Path.as_os_str().is_empty() {
					return Err(Invalid(
						&Path,
						"cannot write the virtual root",
					));
				}

				let mut State = Lock_Write(&self.State);

				if Is_Directory(&State, &Path)
					&& !State.Files.contains_key(&Path)
				{
					return Err(Error::PortErrorEnum::Is_A_Directory(Path));
				}

				Ensure_Parents(&mut State, &Path);

				State.Files.insert(Path, Bytes);

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Stat(Path)
			| Request::PortRequestEnum::Link_Stat(Path) => {
				let Path = Normalize(&Path)?;

				let State = Lock_Read(&self.State);

				if let Some(Bytes) = State.Files.get(&Path) {
					return Ok(Response::PortResponseEnum::Metadata(
						Metadata::PortMetadataRow {
							Kind: Entry_Kind::PortEntry_Kind::File,

							Symlink: false,

							Size: Bytes.len() as u64,

							Creation: None,

							Modification: None,

							Read_Only: false,
						},
					));
				}

				if Is_Directory(&State, &Path) {
					return Ok(Response::PortResponseEnum::Metadata(
						Metadata::PortMetadataRow {
							Kind: Entry_Kind::PortEntry_Kind::Directory,

							Symlink: false,

							Size: 0,

							Creation: None,

							Modification: None,

							Read_Only: false,
						},
					));
				}

				Err(Error::PortErrorEnum::Not_Found(Path))
			},

			Request::PortRequestEnum::Read_Directory(Path) => {
				let Path = Normalize(&Path)?;

				let State = Lock_Read(&self.State);

				if State.Files.contains_key(&Path) {
					return Err(Error::PortErrorEnum::Not_A_Directory(Path));
				}

				if !Is_Directory(&State, &Path) {
					return Err(Error::PortErrorEnum::Not_Found(Path));
				}

				let mut Children: BBTreeMap<
					String,
					Entry_Kind::PortEntry_Kind,
				> = BBTreeMap::new();

				for Key in State.Files.keys() {
					if Key.parent() == Some(Path.as_path()) {
						Children.insert(
							Key.file_name()
								.map(|Each| Each.to_string_lossy().into_owned())
								.unwrap_or_default(),
							Entry_Kind::PortEntry_Kind::File,
						);
					}
				}

				for Key in State.Directories.iter() {
					if Key.parent() == Some(Path.as_path()) {
						Children.insert(
							Key.file_name()
								.map(|Each| Each.to_string_lossy().into_owned())
								.unwrap_or_default(),
							Entry_Kind::PortEntry_Kind::Directory,
						);
					}
				}

				let Entries = Children
					.into_iter()
					.map(|(Name, Kind)| Entry::PortEntryRow { Name, Kind })
					.collect();

				Ok(Response::PortResponseEnum::Entries(Entries))
			},

			Request::PortRequestEnum::Atomic_Replace { Path, Bytes } => {
				self.Execute(Request::PortRequestEnum::Write { Path, Bytes })
			},

			Request::PortRequestEnum::Glob { Root, Pattern } => {
				let Root = Normalize(&Root)?;

				let State = Lock_Read(&self.State);

				if !Is_Directory(&State, &Root) {
					return Err(Error::PortErrorEnum::Not_A_Directory(Root));
				}

				let Pattern_Segments: Vec<&str> = Pattern
					.split('/')
					.filter(|Each| !Each.is_empty())
					.collect();

				let mut Matches: Vec<PathBuf> = Vec::new();

				for Key in State.Files.keys() {
					let Ok(Relative) = Key.strip_prefix(&Root) else {
						continue;
					};

					let Text = Relative.to_string_lossy().replace('\\', "/");

					let Segments: Vec<&str> = Text
						.split('/')
						.filter(|Each| !Each.is_empty())
						.collect();

					if crate::Glob::Match_Segments::Fn(
						&Pattern_Segments,
						&Segments,
					) {
						Matches.push(Key.clone());
					}
				}

				Matches.sort();

				Ok(Response::PortResponseEnum::Matches(Matches))
			},

			Request::PortRequestEnum::Canonical(Path) => {
				let Path = Normalize(&Path)?;

				let State = Lock_Read(&self.State);

				if State.Files.contains_key(&Path)
					|| Is_Directory(&State, &Path)
				{
					return Ok(Response::PortResponseEnum::Canonical(Path));
				}

				Err(Error::PortErrorEnum::Not_Found(Path))
			},

			Request::PortRequestEnum::Exists(Path) => {
				let Path = Normalize(&Path)?;

				let State = Lock_Read(&self.State);

				let Exists = State.Files.contains_key(&Path)
					|| Is_Directory(&State, &Path);

				Ok(Response::PortResponseEnum::Exists(Exists))
			},

			Request::PortRequestEnum::Create_Directory { Path, Recursive } => {
				let Path = Normalize(&Path)?;

				let mut State = Lock_Write(&self.State);

				if State.Files.contains_key(&Path) {
					return Err(Error::PortErrorEnum::Already_Exists(Path));
				}

				if Is_Directory(&State, &Path) {
					if Recursive {
						return Ok(Response::PortResponseEnum::Written);
					}

					return Err(Error::PortErrorEnum::Already_Exists(Path));
				}

				if !Recursive {
					if let Some(Parent) = Path.parent() {
						if !Parent.as_os_str().is_empty()
							&& !Is_Directory(&State, Parent)
						{
							return Err(Error::PortErrorEnum::Not_Found(
								Parent.to_path_buf(),
							));
						}
					}
				}

				Ensure_Parents(&mut State, &Path);

				State.Directories.insert(Path);

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Delete { Path, Recursive } => {
				let Path = Normalize(&Path)?;

				let mut State = Lock_Write(&self.State);

				if State.Files.remove(&Path).is_some() {
					return Ok(Response::PortResponseEnum::Written);
				}

				if !Is_Directory(&State, &Path) {
					return Err(Error::PortErrorEnum::Not_Found(Path));
				}

				if !Recursive && Has_Children(&State, &Path) {
					return Err(Error::PortErrorEnum::IO {
						Path: Path.clone(),

						Description: "directory not empty".to_string(),
					});
				}

				Remove_Subtree(&mut State, &Path);

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Rename {
				Source,

				Destination,

				Overwrite,
			} => {
				let Source = Normalize(&Source)?;

				let Destination = Normalize(&Destination)?;

				let mut State = Lock_Write(&self.State);

				if !State.Files.contains_key(&Source)
					&& !Is_Directory(&State, &Source)
				{
					return Err(Error::PortErrorEnum::Not_Found(Source));
				}

				if Destination.as_os_str().is_empty() {
					return Err(Invalid(
						&Destination,
						"cannot rename to the virtual root",
					));
				}

				if State.Files.contains_key(&Destination)
					|| Is_Directory(&State, &Destination)
				{
					if !Overwrite {
						return Err(Error::PortErrorEnum::Already_Exists(
							Destination,
						));
					}

					Remove_Subtree(&mut State, &Destination);
				}

				Ensure_Parents(&mut State, &Destination);

				Remap_Subtree(&mut State, &Source, &Destination, false);

				Ok(Response::PortResponseEnum::Written)
			},

			Request::PortRequestEnum::Copy {
				Source,

				Destination,

				Overwrite,
			} => {
				let Source = Normalize(&Source)?;

				let Destination = Normalize(&Destination)?;

				let mut State = Lock_Write(&self.State);

				if !State.Files.contains_key(&Source)
					&& !Is_Directory(&State, &Source)
				{
					return Err(Error::PortErrorEnum::Not_Found(Source));
				}

				if Destination.as_os_str().is_empty() {
					return Err(Invalid(
						&Destination,
						"cannot copy to the virtual root",
					));
				}

				if State.Files.contains_key(&Destination)
					|| Is_Directory(&State, &Destination)
				{
					if !Overwrite {
						return Err(Error::PortErrorEnum::Already_Exists(
							Destination,
						));
					}

					Remove_Subtree(&mut State, &Destination);
				}

				Ensure_Parents(&mut State, &Destination);

				Remap_Subtree(&mut State, &Source, &Destination, true);

				Ok(Response::PortResponseEnum::Written)
			},
		}
	}
}

fn Normalize(Path: &Path) -> Result<PathBuf, Error::PortErrorEnum> {
	let Text = Path.to_string_lossy().replace('\\', "/");

	let mut Parts: Vec<String> = Vec::new();

	for Part in Text.split('/') {
		match Part {
			"" | "." => continue,

			".." => {
				return Err(Invalid(
					Path,
					"parent traversal is not allowed in the virtual adapter",
				));
			},

			Other => Parts.push(Other.to_string()),
		}
	}

	Ok(PathBuf::from(Parts.join("/")))
}

fn Invalid(Path: &Path, Reason: &str) -> Error::PortErrorEnum {
	Error::PortErrorEnum::Invalid_Path {
		Path: Path.to_path_buf(),

		Reason: Reason.to_string(),
	}
}

fn Lock_Read(State: &RwLock<State>) -> std::sync::RwLockReadGuard<'_, State> {
	State.read().unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

fn Lock_Write(State: &RwLock<State>) -> std::sync::RwLockWriteGuard<'_, State> {
	State.write().unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

fn Is_Directory(State: &State, Path: &Path) -> bool {
	if Path.as_os_str().is_empty() {
		return true;
	}

	if State.Directories.contains(Path) {
		return true;
	}

	State.Files.keys().any(|Key| Key.starts_with(Path) && Key.as_path() != Path)
		|| State
			.Directories
			.iter()
			.any(|Key| Key.starts_with(Path) && Key.as_path() != Path)
}

fn Has_Children(State: &State, Path: &Path) -> bool {
	State.Files.keys().any(|Key| Key.starts_with(Path) && Key.as_path() != Path)
		|| State
			.Directories
			.iter()
			.any(|Key| Key.starts_with(Path) && Key.as_path() != Path)
}

fn Ensure_Parents(State: &mut State, Path: &Path) {
	let mut Current = Path.parent();

	while let Some(Parent) = Current {
		if Parent.as_os_str().is_empty() {
			break;
		}

		State.Directories.insert(Parent.to_path_buf());

		Current = Parent.parent();
	}
}

fn Remove_Subtree(State: &mut State, Path: &Path) {
	let Files: Vec<PathBuf> = State
		.Files
		.keys()
		.filter(|Key| Key.as_path() == Path || Key.starts_with(Path))
		.cloned()
		.collect();

	for Key in Files {
		State.Files.remove(&Key);
	}

	let Directories: Vec<PathBuf> = State
		.Directories
		.iter()
		.filter(|Key| Key.as_path() == Path || Key.starts_with(Path))
		.cloned()
		.collect();

	for Key in Directories {
		State.Directories.remove(&Key);
	}
}

fn Remap_Subtree(
	State: &mut State,

	Source: &Path,

	Destination: &Path,

	Copy: bool,
) {
	let Files: Vec<(PathBuf, Vec<u8>)> = State
		.Files
		.iter()
		.filter(|(Key, _)| Key.as_path() == Source || Key.starts_with(Source))
		.map(|(Key, Bytes)| (Key.clone(), Bytes.clone()))
		.collect();

	let Directories: Vec<PathBuf> = State
		.Directories
		.iter()
		.filter(|Key| Key.as_path() == Source || Key.starts_with(Source))
		.cloned()
		.collect();

	if !Copy {
		for (Key, _) in &Files {
			State.Files.remove(Key);
		}

		for Key in &Directories {
			State.Directories.remove(Key);
		}
	}

	for (Key, Bytes) in Files {
		let Remapped = Remap(Source, Destination, &Key);

		State.Files.insert(Remapped, Bytes);
	}

	for Key in Directories {
		let Remapped = Remap(Source, Destination, &Key);

		State.Directories.insert(Remapped);
	}
}

fn Remap(Source: &Path, Destination: &Path, Path: &Path) -> PathBuf {
	match Path.strip_prefix(Source) {
		Ok(Suffix) if Suffix.as_os_str().is_empty() => {
			Destination.to_path_buf()
		},

		Ok(Suffix) => Destination.join(Suffix),

		Err(_) => Path.to_path_buf(),
	}
}

use std::{
	path::{Path, PathBuf},
	sync::RwLock,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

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
