//! # LibraryStore::Foundation::Family::Internal

/// The server-side-only families (`Visibility: Internal`).
pub fn Fn() -> Vec<Tabular::Record::Descriptor::Struct> {

	All::Fn().into_iter().filter(|Each| Each.Visibility == "Internal").collect()
}

use super::*;
