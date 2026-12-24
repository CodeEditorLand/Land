//! # Syntactic::TypeScript::Validate::Support::Run_Overlay: Run_Overlay

use std::{
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};
use tsrs_ast::Diagnostic as Compiler_Diagnostic;
use tsrs_core::P;
use tsrs_diagnostics::Category;
use tsrs_execute::{
	execute,
	tsc::{ReadWriteCloser, System},
};
use tsrs_vfs::{FS, FileInfo, FileMode, bundled, osvfs, wrapvfs};

use crate::TypeScript::Validate::Report::Struct as Report;
use crate::TypeScript::Validate::Support::Arguments::Fn as Arguments;
use crate::TypeScript::Validate::Support::Current::Fn as Current;
use crate::TypeScript::Validate::Support::Execute::Fn as Execute;
use crate::TypeScript::Validate::Support::Normalise::Fn as Normalise;

/// Type-check `Source` as if it were at `Path` over the shared overlay and
/// capture system, appending the overlay path to `Arguments`.
pub(in crate::TypeScript::Validate) fn Fn(
	Source:&str,

	Path:&Path,

	mut Arguments:Vec<String>,
) -> Result<Report, String> {
	let Cwd = Current()?;

	let Absolute = match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => PathBuf::from(&Cwd).join(Path),
	};

	let Overlay = Normalise(&Absolute.display().to_string());

	let Canonical = std::fs::canonicalize(&Absolute)
		.map(|Each| Normalise(&Each.display().to_string()))
		.unwrap_or_default();

	let Parent = Absolute
		.parent()
		.map(|Each| Normalise(&Each.display().to_string()))
		.unwrap_or_default();

	let Inner:&'static dyn FS =
		Box::leak(Box::new(bundled::wrap_fs(osvfs::fs())));

	let Replacement = Source.to_string();

	let Size = Source.len() as i64;

	let Name = Absolute
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("Generated.ts")
		.to_string();

	let OverlayKey = Overlay.clone();

	let CanonicalKey = Canonical.clone();

	let Wrapped = wrapvfs::wrap(
		Inner,
		wrapvfs::Replacements {
			directory_exists:Some({
				let ParentKey = Parent.clone();

				Box::new(move |Name:&str| {
					(!ParentKey.is_empty() && Normalise(Name) == ParentKey)
						|| Inner.directory_exists(Name)
				})
			}),

			file_exists:Some({
				let OverlayKey = OverlayKey.clone();

				let CanonicalKey = CanonicalKey.clone();

				Box::new(move |Name:&str| {
					let Clean = Normalise(Name);

					Clean == OverlayKey
						|| (!CanonicalKey.is_empty() && Clean == CanonicalKey)
						|| Inner.file_exists(Name)
				})
			}),

			read_file:Some({
				let OverlayKey = OverlayKey.clone();

				let CanonicalKey = CanonicalKey.clone();

				let Replacement = Replacement.clone();

				Box::new(move |Name:&str| {
					let Clean = Normalise(Name);

					match Clean == OverlayKey
						|| (!CanonicalKey.is_empty() && Clean == CanonicalKey)
					{
						true => Some(Replacement.clone()),

						false => Inner.read_file(Name),
					}
				})
			}),

			stat:Some({
				let OverlayKey = OverlayKey.clone();

				let CanonicalKey = CanonicalKey.clone();

				let Name = Name.clone();

				Box::new(move |Name_At:&str| {
					let Clean = Normalise(Name_At);

					match Clean == OverlayKey
						|| (!CanonicalKey.is_empty() && Clean == CanonicalKey)
					{
						true => {
							match Inner.stat(Name_At) {
								Some(Info) => Some(Info),

								None => {
									Some(FileInfo {
										name:Name.clone(),

										size:Size,

										mode:FileMode::None,

										mod_time:None,
									})
								},
							}
						},

						false => Inner.stat(Name_At),
					}
				})
			}),

			..Default::default()
		},
	);

	Arguments.push(Overlay);

	Ok(Execute(Arguments, Cwd, Arc::new(Wrapped)))
}
