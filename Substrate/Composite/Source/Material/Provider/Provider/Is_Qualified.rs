//! # Composite::Material::Provider::Provider::Is_Qualified: Provider::Is_Qualified

impl Provider {

	/// Whether this provider carries a qualification for its operation.
	pub fn Is_Qualified(&self) -> bool { self.Check().is_ok() }
}

use super::ProviderProvider as Provider;
