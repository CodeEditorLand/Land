//! # Hosted::File::Writes::WriteAtomicStream: stream a reader through a sibling temporary
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Source>) -> Result<u64, String>`: creates `<Path>`'s parent
//!   directory when missing, copies every byte from `<Source>` to a unique
//!   sibling temporary file, flushes and closes it, then renames it over
//!   `<Path>`; when the first rename fails the existing target is removed once
//!   (ignoring only `NotFound`) and the rename retried. Returns the copied byte
//!   count.
//! - `MUST` copy in bounded chunks through `std::io::copy`, so a source of any
//!   size is never buffered whole in memory.
//! - `MUST` keep an existing target's permissions on the temporary before the
//!   rename, so replacing a file does not reset its permissions; a new target
//!   keeps the filesystem's ordinary default permissions.
//! - `MUST` remove its temporary file on every failure (best effort), so a
//!   failed read, write, flush or rename leaves no partial destination file.
//! - Refuses every failure as `Err` naming the path and operation (mechanism:
//!   `Result`/`map_err`).
//! - `Is_Temp(<Name>) -> bool`: answers whether a file name has this writer's
//!   sibling-temporary shape (`.<target>.<pid>.<unique>.tmp`), so cache owners
//!   sweep exactly the temporary files this writer can leave behind.
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or its parent directory.
//! - Does not skip identical bytes; use `WriteChangedBytes::Fn` or
//!   `WriteChanged::Fn` for change-gated writes.
//! - A failed replace after removing the target can leave `<Path>` absent;
//!   callers that need rollback keep their own backup.
//! - Preserves only the existing target's permissions; timestamps, ownership
//!   and alternate data streams are not preserved.

/// Streams `Source` into `At` through a unique sibling temporary file and a
/// rename.
pub fn Fn<Source: Read>(At: &Path, mut Source: Source) -> Result<u64, String> {
	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("create directory {}: {Error}", Parent.display())
			})?;
		}
	}

	let Temp = Temp_Path(At);

	let mut File = match std::fs::File::create(&Temp) {
		Ok(File) => File,

		Err(Error) => {
			let _ = std::fs::remove_file(&Temp);

			return Err(format!("create {}: {Error}", At.display()));
		},
	};

	let Copied = match std::io::copy(&mut Source, &mut File) {
		Ok(Copied) => Copied,

		Err(Error) => {
			drop(File);

			let _ = std::fs::remove_file(&Temp);

			return Err(format!("write {}: {Error}", At.display()));
		},
	};

	if let Err(Error) = File.flush() {
		drop(File);

		let _ = std::fs::remove_file(&Temp);

		return Err(format!("write {}: {Error}", At.display()));
	}

	drop(File);

	if let Ok(Metadata) = std::fs::metadata(At) {
		if let Err(Error) =
			std::fs::set_permissions(&Temp, Metadata.permissions())
		{
			let _ = std::fs::remove_file(&Temp);

			return Err(format!(
				"preserve permissions {}: {Error}",
				At.display()
			));
		}
	}

	Publish(&Temp, At)?;

	Ok(Copied)
}

/// Whether `Name` is one of this writer's sibling temporary file names:
/// `.<target>.<pid>.<unique>.tmp`.
pub fn Is_Temp(Name: &str) -> bool {
	let Some(Body) =
		Name.strip_prefix('.').and_then(|Each| Each.strip_suffix(".tmp"))
	else {
		return false;
	};

	let mut Parts = Body.rsplitn(3, '.');

	let (Some(Unique), Some(PID)) = (Parts.next(), Parts.next()) else {
		return false;
	};

	let Some(Target) = Parts.next() else {
		return false;
	};

	!Target.is_empty()
		&& !Unique.is_empty()
		&& !PID.is_empty()
		&& Unique.chars().all(|Each| Each.is_ascii_digit())
		&& PID.chars().all(|Each| Each.is_ascii_digit())
}

/// Rename `Temp` over `At`, replacing an existing target once when the first
/// rename is refused; remove `Temp` on failure.
fn Publish(Temp: &Path, At: &Path) -> Result<(), String> {
	match std::fs::rename(Temp, At) {
		Ok(()) => Ok(()),

		Err(First) => {
			// Windows refuses to rename onto an existing file; replace the
			// target once and retry.
			if let Err(Remove) = std::fs::remove_file(At) {
				if Remove.kind() != std::io::ErrorKind::NotFound {
					let _ = std::fs::remove_file(Temp);

					return Err(format!(
						"replace {}: rename failed: {First}; remove existing \
						 failed: {Remove}",
						At.display()
					));
				}
			}

			match std::fs::rename(Temp, At) {
				Ok(()) => Ok(()),

				Err(Second) => {
					let _ = std::fs::remove_file(Temp);

					Err(format!(
						"replace {}: rename failed: {First}; retry: {Second}",
						At.display()
					))
				},
			}
		},
	}
}

/// A collision-free temporary sibling beside `At`.
fn Temp_Path(At: &Path) -> PathBuf {
	static NEXT: AtomicU64 = AtomicU64::new(0);

	let Name = At
		.file_name()
		.map(|Name| Name.to_string_lossy().into_owned())
		.unwrap_or_else(|| "file".to_string());

	let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

	At.with_file_name(format!(".{Name}.{}.{Unique}.tmp", std::process::id()))
}

use std::{
	io::{Read, Write},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};
