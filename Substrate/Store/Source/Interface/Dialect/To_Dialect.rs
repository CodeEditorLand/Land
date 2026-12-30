//! # LibraryStore::Interface::Dialect::To_Dialect

/// The pure descriptor behind one store row.
pub fn Fn(Each:&Type) -> Composite::Vocabulary::Dialect::Dialect::Struct {

	Composite::Vocabulary::Dialect::Dialect::Struct {
		Name:Each.Name.clone(),

		Version:Each.Version.clone(),

		Operations:Each.Operations.clone(),
	}
}

use super::*;
