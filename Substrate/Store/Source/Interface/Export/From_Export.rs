//! # LibraryStore::Interface::Export::From_Export: the store row for one pure declaration, with its digest computed

/// The store row for one pure declaration, with its digest computed.
pub fn Fn(Each: &Composite::Vocabulary::Export::Export::ExportExport) -> Type {
	let mut Row = Type {
		ID: Each.ID.clone(),

		Owner: Each.Owner.clone(),

		Dialect: Each.Dialect.clone(),

		Operation: Each.Operation.clone(),

		Schema: Each.Schema.clone(),

		Version: Each.Version.clone(),

		Inputs: Each.Inputs.clone(),

		Outputs: Each.Outputs.clone(),

		Requires: Each.Requires.clone(),

		Provides: Each.Provides.clone(),

		Source: Each.Source.clone(),

		Digest: String::new(),
	};

	Row.Digest = Digest_For::Fn(&Row);

	Row
}

use super::*;
