//! # Hosted::URL::FS_Path: VS Code-compatible decoded URI to filesystem path
//!
//! ## Contract
//!
//! - `Fn(<Scheme>, <Authority>, <Path>, <KeepDriveLetterCase>) -> String`:
//!   computes `fsPath` exactly like VS Code's `uriToFsPath(uri, false)`
//!   (`uri.ts:643-668`) from already-decoded URI components:
//!   - a `file` URI with a non-empty authority and a path longer than one
//!     UTF-16 code unit becomes `//<authority><path>` (UNC form);
//!   - otherwise a leading `/X:` URI drive root has its drive letter lowercased
//!     and the leading slash dropped; with `KeepDriveLetterCase` true the drive
//!     letter case is kept and only the leading slash is dropped;
//!   - on Windows every `/` becomes `\`; on other targets `/` is kept.
//! - `MUST` never panic for any component text.
//!
//! ## Limits
//!
//! - Does not validate the path or check that the file exists.
//! - Components are taken as decoded payload text; percent decoding belongs to
//!   `PercentDecode` / `To_Path`.

/// Computes `fsPath` with the drive letter lowercased.
pub fn Fn(Scheme: &str, Authority: &str, Path: &str) -> String {
	Fn_With(Scheme, Authority, Path, false)
}

/// Computes `fsPath`, optionally keeping the drive letter case.
pub fn Fn_With(
	Scheme: &str,

	Authority: &str,

	Path: &str,

	KeepDriveLetterCase: bool,
) -> String {
	let mut Value_: String;

	if !Authority.is_empty()
		&& Path.encode_utf16().count() > 1
		&& Scheme == "file"
	{
		Value_ = format!("//{}{}", Authority, Path);
	} else if crate::Path::Drive_End::Fn(Path).is_some() {
		if KeepDriveLetterCase {
			Value_ = crate::Path::Strip_Drive_Root::Fn(Path).to_string();
		} else {
			let Bytes = Path.as_bytes();

			Value_ = format!(
				"{}{}",
				(Bytes[1] as char).to_ascii_lowercase(),
				&Path[2..]
			);
		}
	} else {
		Value_ = Path.to_string();
	}

	#[cfg(windows)]
	{
		Value_ = crate::Path::Native::Fn(&Value_).into_owned();
	}

	Value_
}
