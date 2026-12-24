//! # Tabular::Storage::Address::Resolve: Resolve

/// Resolve one address to an absolute path and its repo-relative text.
///
/// The absolute path is what the digest reads; the relative text is what the
/// record stores. One resolution, so writer and reader cannot disagree about
/// which of the two a record means.
pub fn Fn(Store:&Path, At:&str) -> Result<(PathBuf, String), String> {
	if At.is_empty() {
		return Err(String::from("an artefact address cannot be empty"));
	}

	let Root = Root(Store)?;

	let Given = Path::new(At);

	let Target = if Given.is_absolute() {
		Absolute(Given)?
	} else {
		// A relative address is repo-relative, so it is resolved against the
		// Land root rather than the reader's working directory.
		Absolute(&Root.join(Given))?
	};

	let Relative = Target.strip_prefix(&Root).map_err(|_| {
		format!(
			"artefact address `{At}` resolves to `{}`, outside the Land root \
			 `{}`: records carry repo-relative addresses",
			Target.display(),
			Root.display()
		)
	})?;

	let Text = Relative
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect::<Vec<_>>()
		.join("/");

	if Text.is_empty() {
		return Err(format!(
			"artefact address `{At}` names the Land root itself, not an \
			 artefact inside it"
		));
	}

	Ok((Target, Text))
}

use std::path::{Component, Path, PathBuf};

use crate::Storage::Address::Root::Fn as Root;
use crate::Storage::Address::Absolute::Fn as Absolute;
