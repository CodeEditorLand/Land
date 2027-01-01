//! # Composite::Material::Provider::Providers_Qualified: Providers_Qualified

/// Check every provider has a unique name and a qualification for its
/// operation.
pub fn Fn(Providers:&[Provider]) -> Result<(), String> {

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Each in Providers {
		Each.Check()?;

		if !Seen.insert(Each.Name.as_str()) {
			return Err(format!("provider `{}` is declared twice", Each.Name));
		}
	}

	Ok(())
}

use crate::Material::Provider::Provider::ProviderProvider as Provider;
