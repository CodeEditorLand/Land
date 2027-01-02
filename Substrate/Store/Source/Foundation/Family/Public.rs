//! # LibraryStore::Foundation::Family::Public: the families exposed to consumers and `Generated/` (`Visibility: Public`)

/// The families exposed to consumers and `Generated/` (`Visibility: Public`).
pub fn Fn() -> Vec<Tabular::Record::Descriptor::RecordDescriptor> {
	All::Fn().into_iter().filter(|Each| Each.Visibility() == "Public").collect()
}

use super::*;
