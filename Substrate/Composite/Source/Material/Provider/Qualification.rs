//! # Composite::Material::Provider::Qualification: Qualification

/// The qualification of a provider: the Operation it is admitted for and the
/// evidence that admitted it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProviderQualification {
	/// The `Division/Operation` address the qualification covers.
	pub Operation: String,

	/// The evidence (receipt, gate or digest) that qualified the provider.
	pub Evidence: String,
}

pub mod Check;

pub mod Digest;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
