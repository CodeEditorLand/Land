//! # Composite::Material::Provider::Qualification::Check: Qualification::Check

impl Qualification {

	/// Check that the operation is a real Division/Operation and evidence is
	/// named.
	pub fn Check(&self) -> Result<(), String> {
		if self.Evidence.is_empty() {
			return Err(format!(
				"qualification for `{}` names no evidence",

				self.Operation
			));
		}

		if self.Evidence.contains('|')

			|| self.Evidence.contains('\n')

			|| self.Evidence.contains('\r')

		{
			return Err(format!(
				"qualification for `{}` evidence contains a delimiter",

				self.Operation
			));
		}

		let (Division_Name, Operation_Name) =
			self.Operation.split_once('/').ok_or_else(|| {
				format!(
					"qualification `{}` is not a Division/Operation address",

					self.Operation
				)
			})?;

		if !crate::Vocabulary::Catalogue::Division::CatalogueDivision::Find(Division_Name)
			.ok_or_else(|| {
				format!(
					"qualification names unknown Division `{Division_Name}`"
				)
			})?
			.Has_Operation(Operation_Name)

		{
			return Err(format!(
				"qualification names Operation `{Operation_Name}` outside \
				 Division `{Division_Name}`"
			));
		}

		Ok(())
	}
}

use super::ProviderQualification as Qualification;

use crate::Vocabulary::Catalogue::Division::CatalogueDivision as Division;
