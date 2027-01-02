//! # LibraryStore::Runtime::Env::Walk: walk a directory for rs, ts, json, sh and toml files, skipping Target, node_modules, Dependency, .git and test

pub(super) fn Fn(Dir: &std::path::Path, Out: &mut Vec<std::path::PathBuf>) {
	Out.extend(Hosted::Walk::FilesAnySkipping::Fn(
		Dir,
		&["rs", "ts", "json", "sh", "toml"],
		&["Target", "node_modules", "Dependency", ".git", "test"],
	));
}

use super::*;
