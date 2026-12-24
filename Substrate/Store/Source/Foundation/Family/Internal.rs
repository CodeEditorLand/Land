//! # LibraryStore::Foundation::Family::Internal

use super::*;

/// The server-side-only families (`Visibility: Internal`).
pub fn Fn() -> Vec<Tabular::Record::Descriptor::Struct> {
	All::Fn().into_iter().filter(|Each| Each.Visibility == "Internal").collect()
}
