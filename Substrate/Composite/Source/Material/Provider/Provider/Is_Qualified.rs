//! # Composite::Material::Provider::Provider::Is_Qualified: Provider::Is_Qualified

use super::Struct as Provider;

impl Provider {
	/// Whether this provider carries a qualification for its operation.
	pub fn Is_Qualified(&self) -> bool { self.Check().is_ok() }
}
