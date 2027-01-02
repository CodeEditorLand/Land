//! # LibraryStore::Interface::Dialect::From_Dialect: the store row for one pure descriptor, with its digest computed

/// The store row for one pure descriptor, with its digest computed.
pub fn Fn(
	Each: &Composite::Vocabulary::Dialect::Dialect::DialectDialect,
) -> Type {
	let mut Row = Type {
		Name: Each.Name.clone(),

		Version: Each.Version.clone(),

		Operations: Each.Operations.clone(),

		Digest: String::new(),
	};

	Row.Digest = Digest_For::Fn(&Row);

	Row
}

use super::*;
