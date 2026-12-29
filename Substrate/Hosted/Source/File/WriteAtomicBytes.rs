//! # Hosted::File::WriteAtomicBytes: write bytes through a sibling temporary
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<(), String>`: creates `<Path>`'s parent
//!   directory when missing, writes `<Bytes>` to a unique sibling temporary
//!   file and renames it over `<Path>`; when the first rename fails the
//!   existing target is removed once (ignoring only `NotFound`) and the rename
//!   retried.
//! - `WriteAtomic::Fn(<Path>, <Text>)` delegates here with `Text.as_bytes()`,
//!   so text and arbitrary bytes share one atomic writer.
//! - Refuses every failure as `Err` naming the path and operation (mechanism:
//!   `Result`/`map_err`).
//! - `MUST` remove its temporary file on every failure (best effort).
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

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};

/// Writes `Bytes` to `At` through a unique sibling temporary file and a rename.
pub fn Fn(At:&Path, Bytes:&[u8]) -> Result<(), String> {
	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("create directory {}: {Error}", Parent.display())
			})?;
		}
	}

	let Temp = Temp_Path(At);

	if let Err(Error) = std::fs::write(&Temp, Bytes) {
		let _ = std::fs::remove_file(&Temp);

		return Err(format!("write {}: {Error}", Temp.display()));
	}

	match std::fs::rename(&Temp, At) {
		Ok(()) => Ok(()),

		Err(First) => {
			// Windows refuses to rename onto an existing file; replace the
			// target once and retry.
			if let Err(Remove) = std::fs::remove_file(At) {
				if Remove.kind() != std::io::ErrorKind::NotFound {
					let _ = std::fs::remove_file(&Temp);

					return Err(format!(
						"replace {}: rename failed: {First}; remove existing \
						 failed: {Remove}",
						At.display()
					));
				}
			}

			match std::fs::rename(&Temp, At) {
				Ok(()) => Ok(()),

				Err(Second) => {
					let _ = std::fs::remove_file(&Temp);

					Err(format!(
						"replace {}: rename failed: {First}; retry: {Second}",
						At.display()
					))
				},
			}
		},
	}
}

/// Whether `Name` is one of this writer's sibling temporary file names:
/// `.<target>.<pid>.<unique>.tmp`.
pub fn Is_Temp(Name:&str) -> bool {
	let Some(Body) = Name.strip_prefix('.').and_then(|Each| Each.strip_suffix(".tmp"))
	else {
		return false;
	};

	let mut Parts = Body.rsplitn(3, '.');

	let (Some(Unique), Some(Pid)) = (Parts.next(), Parts.next()) else {
		return false;
	};

	let Some(Target) = Parts.next() else {
		return false;
	};

	!Target.is_empty()
		&& !Unique.is_empty()
		&& !Pid.is_empty()
		&& Unique.chars().all(|Each| Each.is_ascii_digit())
		&& Pid.chars().all(|Each| Each.is_ascii_digit())
}

/// A collision-free temporary sibling beside `At`.
fn Temp_Path(At:&Path) -> PathBuf {
	static NEXT:AtomicU64 = AtomicU64::new(0);

	let Name = At
		.file_name()
		.map(|Name| Name.to_string_lossy().into_owned())
		.unwrap_or_else(|| "file".to_string());

	let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

	At.with_file_name(format!(".{Name}.{}.{Unique}.tmp", std::process::id()))
}
