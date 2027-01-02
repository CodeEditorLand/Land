//! # Constructive::Requirement::Requirements_Test::Support::Files: collect every file under a root, skipping Target, Dependency, node_modules, Documentation, SideCar and NODE

pub fn Fn(Root: &Path, Out: &mut Vec<std::path::PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Root) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		let Text = Hosted::Path::Slash::Fn(&Path.to_string_lossy());

		if Text.contains("/Target/")
			|| Text.contains("/Dependency/")
			|| Text.contains("/node_modules/")
			|| Text.contains("/Documentation/")
			|| Text.contains("/SideCar/")
			|| Text.contains("/NODE/")
		{
			continue;
		}

		if Path.is_dir() {
			Fn(&Path, Out);
		} else {
			Out.push(Path);
		}
	}
}

use std::path::{Path, PathBuf};

use Store::Build::Model;

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::StoreLock::Fn as Store_Lock,
};
