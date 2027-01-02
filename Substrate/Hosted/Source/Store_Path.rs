//! # Hosted::Store_Path: the one knowledge-store path and selector owner
//!
//! ## Contract
//!
//! - `Const`: the repository-relative knowledge store file `Target/Knowledge.redb`.
//!   `Path(Root)` joins it to one checkout root once.
//! - `Selector(Label)`: `<Const>#<Label>`; `Has_Selector`, `Strip_Selector`,
//!   `Is_Selector` and `Starts_With_Store` classify a store file or one of its
//!   section selectors without naming the store literal at the call site.
//! - `MUST` be the one spelling of the store file path and selector shape;
//!   `Common::Profile::Layout::Build::StoreFile` delegates to this owner, and
//!   store classification sites read these predicates instead of repeating
//!   `Target/Knowledge.redb`.
//!
//! ## Limits
//!
//! - Path text only: never opens, creates, locks or digests the store.
//! - Store-kind-derived selector labels (`Derived_Selector`) stay with the
//!   Common Layout owner where the Store kind rows live; this module owns the
//!   path and the selector shape only.

/// The repository-relative knowledge store file.
pub const Const: &str = "Target/Knowledge.redb";

/// The knowledge store file under one checkout root.
pub fn Path(Root: &Path) -> PathBuf { Root.join(Const) }

/// Canonical store selector `<Const>#<Label>` for one store section.
pub fn Selector(Label: &str) -> String { format!("{}#{}", Const, Label) }

/// Whether `Path` carries a store selector suffix (`<Const>#...`).
pub fn Has_Selector(Path: &str) -> bool {
	Path.strip_prefix(Const)
		.is_some_and(|Rest| Rest.starts_with('#'))
}

/// The selector label after `<Const>#`, or `None` when `Path` is not a store
/// selector.
pub fn Strip_Selector(Path: &str) -> Option<&str> {
	Path.strip_prefix(Const).and_then(|Rest| Rest.strip_prefix('#'))
}

/// Whether `Path` is the store file itself or one of its selectors.
pub fn Is_Selector(Path: &str) -> bool {
	Path == Const || Has_Selector(Path)
}

/// Whether `Path` starts with the store file path (legacy prefix test).
pub fn Starts_With_Store(Path: &str) -> bool { Path.starts_with(Const) }

#[cfg(test)]
mod Test {
	#[test]
	fn Joins_The_Store_Path_Under_One_Root() {
		assert_eq!(
			super::Path(std::path::Path::new("/land")),
			std::path::PathBuf::from("/land/Target/Knowledge.redb")
		);

		assert_eq!(super::Const, "Target/Knowledge.redb");
	}

	#[test]
	fn Classifies_Selectors_And_Refuses_Other_Paths() {
		let Store = super::Const;

		let Section = super::Selector("DerivedStateAuthority");

		assert_eq!(Section, "Target/Knowledge.redb#DerivedStateAuthority");

		assert!(super::Is_Selector(Store), "the store file is a selector site");

		assert!(super::Has_Selector(&Section), "a section selector matches");

		assert_eq!(
			super::Strip_Selector(&Section),
			Some("DerivedStateAuthority")
		);

		assert_eq!(super::Strip_Selector(Store), None);

		assert!(!super::Has_Selector("Target/Knowledge.redb.bak"));

		assert!(!super::Is_Selector("Target/Knowledge.redb.bak"));

		assert!(
			super::Starts_With_Store("Target/Knowledge.redb.bak"),
			"the legacy prefix predicate keeps its prefix shape"
		);

		assert!(!super::Has_Selector("Other/Knowledge.redb#X"));
	}
}

use std::path::{Path, PathBuf};
