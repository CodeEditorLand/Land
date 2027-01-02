//! # LibraryStore::Interface::Export::To_Export: the pure declaration behind one store row

/// The pure declaration behind one store row.
pub fn Fn(Each: &Type) -> Composite::Vocabulary::Export::Export::ExportExport {
	Composite::Vocabulary::Export::Export::ExportExport {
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
	}
}

use super::*;
