//! # LibraryStore::Runtime::Publish::SCHEMA: the schema this module writes

/// The schema this module writes.
///
/// `dev` while the tools are still being developed: the record shape is
/// changing, and a numbered major per change would force a republish for every
/// implementation edit. The id is still checked (`Ask` refuses a schema it does
/// not write), but `dev` is not a compatibility promise - a stable release will
/// name its major, and older records are refused by name rather than
/// reinterpreted.
pub const Const: &str = "Land.Knowledge.Artefact/dev";

use super::*;
