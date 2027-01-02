//! # LibraryStore::Foundation::Family::Internal: the server-side-only families (`Visibility: Internal`)

/// The server-side-only families (`Visibility: Internal`).
pub fn Fn() -> Vec<Tabular::Record::Descriptor::RecordDescriptor> {
	All::Fn()
		.into_iter()
		.filter(|Each| Each.Visibility() == "Internal")
		.collect()
}

use super::*;
