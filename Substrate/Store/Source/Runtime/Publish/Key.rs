//! # LibraryStore::Runtime::Publish::Key: the artefact table key

/// The Artefact table key: `Element/Kind`.
///
/// One composer for the writer, the remover and the keyed reader, so a record
/// is stored and asked for under the same name.
pub fn Fn(Element: &str, Kind: &str) -> String { format!("{Element}/{Kind}") }
