//! # LibraryStore::Contract::Feature::Type_Aliases: meaning-aware aliases: a capability id that has no declaration of its own name maps to the VSCode type that carries the same meaning

/// Meaning-aware aliases: a capability id that has no declaration of its own
/// name maps to the VSCode type that carries the same meaning.
pub const Const: &[(&str, &[&str])] = &[
	("CommandRelay", &["ICommandService"]),
	(
		"DocumentService",
		&["IFileService", "ITextFileService", "IDocumentService"],
	),
	(
		"Window",
		&["IWindowsMainService", "IWindowState", "IWindowConfiguration"],
	),
];

use super::*;
