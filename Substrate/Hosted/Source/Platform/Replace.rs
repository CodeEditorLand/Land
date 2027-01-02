//! # Hosted::Platform::Replace: atomic file replace through a sibling temporary
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Bytes>) -> Result<(), String>`: creates missing parent
//!   directories, writes `<Bytes>` to a unique sibling temporary file, flushes
//!   it and renames it over `<Path>`. The write and the rename each run under
//!   `Retry_Lock::Fn` with the default policy, so a transient Windows sharing,
//!   mapping or antivirus lock is retried instead of failing immediately.
//! - When the rename fails with a non-transient error the existing target is
//!   removed once (ignoring only `NotFound`) and the rename retried, matching
//!   `File::Writes::WriteAtomicBytes`. When the first rename fails with a transient
//!   lock error the target is left in place and the rename is retried.
//! - `Write(<Path>, <Text>) -> Result<(), String>` delegates with UTF-8 bytes.
//! - `MUST` remove its temporary file on every failure (best effort).
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or its parent directory, and does not
//!   skip identical bytes; use `File::Writes::WriteChanged` for change-gated writes.
//! - A failed replace after removing the target can leave `<Path>` absent;
//!   callers that need rollback keep their own backup or use
//!   `File::Writes::Transaction`.

/// Atomically replaces `At` with `Bytes`.
pub fn Fn(At: &Path, Bytes: &[u8]) -> Result<(), String> {
	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent).map_err(|Error| {
				format!("create directory {}: {Error}", Parent.display())
			})?;
		}
	}

	let Temp = Temp_Path(At);

	let Written = super::Retry_Lock::Fn(
		|| -> std::io::Result<()> {
			let mut File =
				OpenOptions::new().write(true).create_new(true).open(&Temp)?;

			File.write_all(Bytes)?;

			File.flush()?;

			Ok(())
		},
		super::Retry_Lock::Is_Transient,
		super::Retry_Lock::Policy::default(),
	);

	if let Err(Error) = Written {
		let _ = std::fs::remove_file(&Temp);

		return Err(format!("write {}: {Error}", Temp.display()));
	}

	let Renamed = super::Retry_Lock::Fn(
		|| Replace_Once(&Temp, At),
		super::Retry_Lock::Is_Transient,
		super::Retry_Lock::Policy::default(),
	);

	match Renamed {
		Ok(()) => Ok(()),

		Err(Error) => {
			let _ = std::fs::remove_file(&Temp);

			Err(format!("replace {}: {Error}", At.display()))
		},
	}
}

/// Atomically replaces `At` with `Text`.
pub fn Write(At: &Path, Text: &str) -> Result<(), String> {
	Fn(At, Text.as_bytes())
}

/// Renames `Temp` over `At`, falling back to one remove-then-rename attempt
/// for a non-transient refusal.
fn Replace_Once(Temp: &Path, At: &Path) -> std::io::Result<()> {
	match std::fs::rename(Temp, At) {
		Ok(()) => Ok(()),

		Err(First) => {
			if super::Retry_Lock::Is_Transient(&First) {
				return Err(First);
			}

			match std::fs::remove_file(At) {
				Ok(()) => {},

				Err(Remove)
					if Remove.kind() == std::io::ErrorKind::NotFound => {},

				Err(Remove) => {
					return Err(std::io::Error::new(
						Remove.kind(),
						format!(
							"rename failed: {First}; remove existing failed: \
							 {Remove}"
						),
					));
				},
			}

			std::fs::rename(Temp, At).map_err(|Second| {
				std::io::Error::new(
					Second.kind(),
					format!("rename failed: {First}; retry: {Second}"),
				)
			})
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
	fs::OpenOptions,
	io::Write as Write_Bytes,
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
};
