//! # Hosted::ErrorTaxonomy::Vocabulary::Shape: payload shape of the matching `Error_Common::Enum` variant

/// Payload shape of the matching `Error_Common::Enum` variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Single unnamed payload, e.g. `FileSystemNotFound(PathBuf)`.
	Tuple,

	/// Named payload fields, e.g. `FileSystemIO { Path, Description }`.
	Struct,
}
