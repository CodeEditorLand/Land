//! # Hosted::Environment::Toolchain::Search: executable lookup over PATH and PATHEXT
//!
//! ## Contract
//!
//! - `Suffixes(Program)`: the executable suffixes tried for a bare program; a
//!   program that already carries an extension tries only the literal name,
//!   Windows honours `PATHEXT` in order (defaulting to `.COM;.EXE;.BAT;.CMD`)
//!   and other hosts try the literal name.
//! - `Path(Program)`: the first existing file on the live `PATH` for a bare
//!   name; a path with a separator or an empty name is `None`.
//! - `Program(Name)`/`Program_OS(Name)`: the resolved path when found, else the
//!   name unchanged.
//! - `Override(Row, Value)`: an existing executable file, or an installation
//!   directory containing the tool (`MSVC` probes its Visual C++ layouts).
//! - `MUST` read `PATH`/`PATHEXT` through `Environment::Read`; never a raw
//!   process read.
//!
//! ## Limits
//!
//! - Checks file existence only; it does not execute or check the executable
//!   bit.
//! - Does not expand variables or search the current directory unless it is on
//!   `PATH`.

/// The executable suffixes tried for `Program`.
pub fn Suffixes(Program:&str) -> Vec<String> {

	let Path_Ext = Read::String(Typed::PATHEXT);

	Suffixes_From(Program, Path_Ext.as_deref(), cfg!(windows))
}

/// Pure suffix selection used by `Suffixes` and its tests.
pub fn Suffixes_From(
	Program:&str,

	Path_Ext:Option<&str>,

	Windows:bool,
) -> Vec<String> {

	if Standard_Path::new(Program).extension().is_some() {
		return vec![String::new()];
	}

	if !Windows {
		return vec![String::new()];
	}

	let Raw = Path_Ext.unwrap_or(".COM;.EXE;.BAT;.CMD");

	let mut Out:Vec<String> = Raw
		.split(';')
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.map(|Each| {
			match Each.starts_with('.') {
				true => Each.to_string(),

				false => format!(".{Each}"),
			}
		})
		.collect();

	if Out.is_empty() {
		Out = [".COM", ".EXE", ".BAT", ".CMD"]
			.iter()
			.map(|Each| (*Each).to_string())
			.collect();
	}

	Out
}

/// The full path of a bare `Program` on the live `PATH`.
pub fn Path(Program:&str) -> Option<PathBuf> {

	let Name = Standard_Path::new(Program);

	if Program.is_empty()

		|| Name.is_absolute()

		|| Name.components().count() > 1
		|| Program.contains('/')

		|| Program.contains('\\')

	{
		return None;
	}

	let Base = Read::OS(Typed::PATH)?;

	let Extensions = Suffixes(Program);

	for Directory in std::env::split_paths(&Base) {
		if Directory.as_os_str().is_empty() {
			continue;
		}

		for Suffix in &Extensions {
			let Candidate = Directory
				.join(format!("{Program}{}", Suffix.to_ascii_lowercase()));

			if Candidate.is_file() {
				return Some(Candidate);
			}
		}
	}

	None
}

/// The resolved path string for `Name`, else `Name` unchanged.
pub fn Program(Name:&str) -> String {

	match Path(Name) {
		Some(Found) => Found.to_string_lossy().into_owned(),

		None => Name.to_string(),
	}
}

/// The resolved OS string for `Name`, else `Name` unchanged.
pub fn Program_OS(Name:&str) -> OsString {

	match Path(Name) {
		Some(Found) => Found.into_os_string(),

		None => OsString::from(Name),
	}
}

/// Resolve one executable override value for a descriptor row.
pub fn Override(Row:&Descriptor, Value:&str) -> Option<PathBuf> {

	let Path = Standard_Path::new(Value);

	if Path.is_file() {
		return Some(Path.to_path_buf());
	}

	if !Path.is_dir() {
		return None;
	}

	let Suffix = Exe_Suffix::Const;

	if Row.Tool == Tool::MSVC {
		for Sub in [
			format!("bin/Hostx64/x64/cl{Suffix}"),

			format!("bin/Hostx64/x64/link{Suffix}"),

			format!("bin/x64/cl{Suffix}"),
		] {
			let Candidate = Path.join(Sub);

			if Candidate.is_file() {
				return Some(Candidate);
			}
		}
	}

	for Candidate in [
		Path.join(Row.Program),

		Path.join("bin").join(Row.Program),

		Path.join(format!("{}{}", Row.Program, Suffix)),

		Path.join("bin").join(format!("{}{}", Row.Program, Suffix)),
	] {
		if Candidate.is_file() {
			return Some(Candidate);
		}
	}

	None
}

use std::{
	ffi::OsString,
	path::{Path as Standard_Path, PathBuf},
};

use super::{
	super::{Read, Typed},
	Descriptor::Descriptor,
	Tool::Tool,
};

use crate::Platform::Exe_Suffix;
