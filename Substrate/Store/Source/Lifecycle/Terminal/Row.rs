//! # LibraryStore::Lifecycle::Terminal::Row: build one terminal row from id, owner, kind, trigger, code and cleanup with the standard gate

pub(super) fn Fn(
	ID: &str,

	Owner: &str,

	Kind: &str,

	Trigger: &str,

	Code: &str,

	Cleanup: &[&str],
) -> Type {
	Type {
		Cleanup: Cleanup.iter().map(|Each| Each.to_string()).collect(),

		Code: String::from(Code),

		Gate: String::from("cargo test -p Build"),

		ID: String::from(ID),

		Kind: String::from(Kind),

		Owner: String::from(Owner),

		Trigger: String::from(Trigger),
	}
}

use super::*;
