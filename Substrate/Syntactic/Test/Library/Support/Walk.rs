//! # Syntactic::Test::Library::Support::Walk: Every `.rs` file under one directory.

use std::path::Path;

pub fn Fn(One:&Path, Into:&mut Vec<std::path::PathBuf>) {
	for Each in std::fs::read_dir(One).expect("reads") {
		let Path = Each.expect("entry").path();

		if Path.is_dir() {
			Walk(&Path, Into);
		} else if Path.extension().is_some_and(|Each| Each == "rs") {
			Into.push(Path);
		}
	}
}
