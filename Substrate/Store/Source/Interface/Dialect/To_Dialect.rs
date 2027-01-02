//! # LibraryStore::Interface::Dialect::To_Dialect: the pure descriptor behind one store row

/// The pure descriptor behind one store row.
pub fn Fn(
	Each: &Type,
) -> Composite::Vocabulary::Dialect::Dialect::DialectDialect {
	Composite::Vocabulary::Dialect::Dialect::DialectDialect {
		Name: Each.Name.clone(),

		Version: Each.Version.clone(),

		Operations: Each.Operations.clone(),
	}
}

use super::*;
