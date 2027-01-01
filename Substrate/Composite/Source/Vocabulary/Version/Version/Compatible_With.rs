//! # Composite::Vocabulary::Version::Version::Compatible_With: Version::Compatible_With

impl Version {

	/// Whether this consumer version is compatible with `Provider`.
	///
	/// The major MUST match. A higher provider minor is compatible; an equal
	/// minor requires the consumer patch to be no greater than the provider
	/// patch (an absent patch counts as `0`).
	pub fn Compatible_With(&self, Provider:&Self) -> bool {
		if self.Major != Provider.Major {
			return false;
		}

		if self.Minor != Provider.Minor {
			return self.Minor < Provider.Minor;
		}

		self.Patch.unwrap_or(0) <= Provider.Patch.unwrap_or(0)
	}
}

use super::VersionVersion as Version;

use crate::Material::Provider::Provider::ProviderProvider as Provider;
