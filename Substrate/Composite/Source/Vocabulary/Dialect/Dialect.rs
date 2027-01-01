//! # Composite::Vocabulary::Dialect::Dialect: Dialect

/// One namespaced, versioned vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialectDialect {
	/// Dialect name, e.g. `rest.assembly`.
	pub Name: String,

	/// Dialect version, e.g. `0.1`.
	pub Version: String,

	/// Closed operation names.
	pub Operations: Vec<String>,
}

pub mod Check;

pub mod Compatible_With;

pub mod Digest;

pub mod Has;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Vocabulary::Version::Version::VersionVersion as Version;
