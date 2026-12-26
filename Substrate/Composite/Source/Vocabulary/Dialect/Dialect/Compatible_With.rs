//! # Composite::Vocabulary::Dialect::Dialect::Compatible_With: Dialect::Compatible_With

impl Dialect {

	/// Whether this dialect's version is compatible with `Provider`'s.
	pub fn Compatible_With(&self, Provider:&Self) -> bool {
		match (
			crate::Vocabulary::Version::Version::Struct::Parse(&self.Version),

			crate::Vocabulary::Version::Version::Struct::Parse(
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

use super::Struct as Dialect;

use crate::{
	Material::Provider::Provider::Struct as Provider,
	Vocabulary::Version::Version::Struct as Version,
};
