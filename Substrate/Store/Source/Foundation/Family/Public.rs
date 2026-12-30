//! # LibraryStore::Foundation::Family::Public

/// The families exposed to consumers and `Generated/` (`Visibility: Public`).
pub fn Fn() -> Vec<Tabular::Record::Descriptor::Struct> {

	All::Fn().into_iter().filter(|Each| Each.Visibility == "Public").collect()
}

use super::*;
