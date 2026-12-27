//! # Hosted::File::WriteAtomic: write a file through a sibling temporary
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>) -> Result<(), String>`: creates `<Path>`'s parent
//!   directory when missing, writes `<Text>` to a unique sibling temporary file
//!   and renames it over `<Path>`; when the first rename fails the existing
//!   target is removed once (ignoring only `NotFound`) and the rename retried.
//! - Refuses every failure as `Err` naming the path and operation (mechanism:
//!   `Result`/`map_err`).
//! - `MUST` remove its temporary file on every failure (best effort).
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or its parent directory.
//! - Does not skip identical bytes; use `WriteChanged::Fn` for change-gated
//!   writes.
//! - A failed replace after removing the target can leave `<Path>` absent;
//!   callers that need rollback keep their own backup.

/// Writes `Text` to `At` through a unique sibling temporary file and a rename.
pub fn Fn(At:&Path, Text:&str) -> Result<(), String> {
	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("create directory {}: {Error}", Parent.display())
			})?;
		}
	}

	let Temp = Temp_Path(At);

	if let Err(Error) = std::fs::write(&Temp, Text.as_bytes()) {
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

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};
