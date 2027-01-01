//! # LibraryStore::Build::Check::Run::Model::Every_Document_Event_Is_Modelled: the document state events are Event rows
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: checks the fixed list of
//!   document state events exists in the `Event` table and reports a missing
//!   one as `Every_Document_Event_Is_Modelled`, subject `Service/Name`.
//!
//! ## Limits
//!
//! - The list is the state derivation's input, not derived from the source.

/// The document state events are Event rows.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	// The events the Document state derivation listens to are Event rows: the
	// state machine is derived from the pinned source, not from a hand list.
	{
		let Events = S!(crate::Lifecycle::Event::Read(Store) |> Default);

		for (Service, Name) in [
			("ITextFileEditorModel", "onDidSave"),

			("ITextFileEditorModel", "onDidSaveError"),

			("ITextFileEditorModel", "onDidChangeOrphaned"),

			("ITextFileEditorModel", "onDidChangeReadonly"),

			("ITextFileEditorModel", "onDidChangeEncoding"),

			("ITextFileEditorModelManager", "onDidChangeDirty"),

			("ITextFileEditorModelManager", "onDidRevert"),

			("TextFileEditorModel", "onDidChangeContent"),

			("TextFileEditorModel", "onDidChangeDirty"),

			("TextFileEditorModel", "onDidRevert"),

			("TextFileEditorModel", "onDidSave"),

			("TextModel", "onDidChangeContent"),

			("TextModel", "onWillDispose"),
		] {
			if !Events
				.iter()
				.any(|Each| Each.Service == Service && Each.Name == Name)

			{
				Out.push(One(
					"Every_Document_Event_Is_Modelled",

					&format!("{Service}/{Name}"),

					"Error",

					"document state event is not modelled: add an Event row \
					 for this service and event",
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
