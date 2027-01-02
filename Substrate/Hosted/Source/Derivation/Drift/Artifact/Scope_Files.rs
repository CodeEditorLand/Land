//! # Hosted::Derivation::Drift::Artifact::Scope_Files: list one owned output scope's files root-relative and sorted

/// List every file below one root-relative directory or glob scope as sorted
/// root-relative paths; an unreadable base or invalid glob yields no files.
pub(super) fn Fn(Root: &Path, Scope: &str) -> Vec<String> {
	let Has_Glob =
		Scope.contains('*') || Scope.contains('?') || Scope.contains('[');

	if !Has_Glob {
		let Base = Root.join(Scope);

		if !Base.is_dir() {
			return Vec::new();
		}

		let Files = crate::Walk::FilesAny::Fn(&Base, &[]);

		let mut Out: Vec<String> = Files
			.iter()
			.filter_map(|Path| crate::Path::Relative::Fn(Root, Path))
			.collect();

		Out.sort();

		return Out;
	}

	let Glob = match globset::Glob::new(Scope) {
		Ok(Glob) => Glob,

		Err(_) => return Vec::new(),
	};

	let Matcher = Glob.compile_matcher();

	let Prefix = Scope.split(['*', '?', '[']).next().unwrap_or("");

	let Base_Relative = match Prefix.rfind('/') {
		Some(At) => &Prefix[..At],

		None => "",
	};

	let Base = match Base_Relative.is_empty() {
		true => Root.to_path_buf(),

		false => Root.join(Base_Relative),
	};

	if !Base.is_dir() {
		return Vec::new();
	}

	let Files = crate::Walk::FilesAny::Fn(&Base, &[]);

	let mut Out: Vec<String> = Files
		.iter()
		.filter_map(|Path| crate::Path::Relative::Fn(Root, Path))
		.filter(|Relative| Matcher.is_match(Relative.as_str()))
		.collect();

	Out.sort();

	Out
}

use std::path::Path;
