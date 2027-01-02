//! # LibraryStore::Runtime::Env::Sources: every source file the env reader scan walks: Element and Substrate `Source` trees, `Configuration/Build.rs` or `Build.rs`, and `package.json`

/// Every source file the env reader scan walks:
/// `Element/*/Configuration/Source` (legacy `Element/*/Source` while Elements
/// migrate), `Substrate/*/Source`, each `Configuration/Build.rs` or legacy
/// `Build.rs`, and `package.json`.
pub(super) fn Fn(Root: &std::path::Path) -> Vec<std::path::PathBuf> {
	let mut Source: Vec<std::path::PathBuf> = Vec::new();

	for Dir in ["Element", "Substrate"] {
		let Base = Root.join(Dir);

		let Ok(Entries) = std::fs::read_dir(&Base) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let At = Entry.path();

			if At.is_dir() {
				let Current = At.join("Configuration/Source");

				Walk::Fn(
					&(if Current.is_dir() {
						Current
					} else {
						At.join("Source")
					}),
					&mut Source,
				);

				let Build = {
					let Current = At.join("Configuration/Build.rs");

					if Current.is_file() {
						Current
					} else {
						At.join("Build.rs")
					}
				};

				if Build.is_file() {
					Source.push(Build);
				}

				let Package = At.join("package.json");

				if Package.is_file() {
					Source.push(Package);
				}
			}
		}
	}

	Source.sort();

	Source
}

use super::*;
