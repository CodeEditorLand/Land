//! # Composite::Vocabulary::Dialect::Dialect::Compatible_With: Dialect::Compatible_With

impl Dialect {
	/// Whether this dialect's version is compatible with `Provider`'s.
	pub fn Compatible_With(&self, Provider: &Self) -> bool {
		match (
			crate::Vocabulary::Version::Version::VersionVersion::Parse(
				&self.Version,
			),
			crate::Vocabulary::Version::Version::VersionVersion::Parse(
				&Provider.Version,
			),
		) {
			(Some(Consumer), Some(Provided)) => {
				Consumer.Compatible_With(&Provided)
			},

			_ => false,
		}
	}
}

use super::DialectDialect as Dialect;
use crate::{
	Material::Provider::Provider::ProviderProvider as Provider,
	Vocabulary::Version::Version::VersionVersion as Version,
};
