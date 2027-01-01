//! # Composite::Material::Assembly::Check: Assembly::Check

impl Assembly {

	/// Check that the assembly is named and has no duplicate edges.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("assembly has no name"));
		}

		if self.Name.contains('|')

			|| self.Name.contains('\n')

			|| self.Name.contains('\r')

		{
			return Err(format!(
				"assembly `{}` name contains a delimiter",

				self.Name
			));
		}

		if self.Is_Empty() {
			return Err(format!("assembly `{}` names no material", self.Name));
		}

		let mut Seen = bbtree::unsync::BBTreeSet::new();

		for Material in &self.Materials {
			if !Seen.insert(Material.as_str()) {
				return Err(format!(
					"assembly `{}` repeats material `{Material}`",

					self.Name
				));
			}

			if Material.contains(',')

				|| Material.contains('|')

				|| Material.contains('\n')

				|| Material.contains('\r')

			{
				return Err(format!(
					"assembly `{}` material `{Material}` contains a delimiter",

					self.Name
				));
			}
		}

		let mut Nested = bbtree::unsync::BBTreeSet::new();

		for Assembly in &self.Assemblies {
			if Assembly.is_empty() {
				return Err(format!(
					"assembly `{}` names an empty nested assembly",

					self.Name
				));
			}

			if !Nested.insert(Assembly.as_str()) {
				return Err(format!(
					"assembly `{}` repeats assembly `{Assembly}`",

					self.Name
				));
			}

			if Assembly.contains(',')

				|| Assembly.contains('|')

				|| Assembly.contains('\n')

				|| Assembly.contains('\r')

			{
				return Err(format!(
					"assembly `{}` nested assembly `{Assembly}` contains a \
					 delimiter",
					self.Name
				));
			}
		}

		for Material in &self.Materials {
			if Material.is_empty() {
				return Err(format!(
					"assembly `{}` names an empty material",

					self.Name
				));
			}
		}

		let mut Required = bbtree::unsync::BBTreeSet::new();

		for Key in &self.Requires {
			if Key.is_empty() {
				return Err(format!(
					"assembly `{}` requires an empty key",

					self.Name
				));
			}

			if !Required.insert(Key.as_str()) {
				return Err(format!(
					"assembly `{}` repeats required key `{Key}`",

					self.Name
				));
			}

			if Key.contains(',')

				|| Key.contains('|')

				|| Key.contains('\n')

				|| Key.contains('\r')

			{
				return Err(format!(
					"assembly `{}` required key `{Key}` contains a delimiter",

					self.Name
				));
			}
		}

		let mut Provided = bbtree::unsync::BBTreeSet::new();

		for Key in &self.Provides {
			if Key.is_empty() {
				return Err(format!(
					"assembly `{}` provides an empty key",

					self.Name
				));
			}

			if !Provided.insert(Key.as_str()) {
				return Err(format!(
					"assembly `{}` repeats provided key `{Key}`",

					self.Name
				));
			}

			if Key.contains(',')

				|| Key.contains('|')

				|| Key.contains('\n')

				|| Key.contains('\r')

			{
				return Err(format!(
					"assembly `{}` provided key `{Key}` contains a delimiter",

					self.Name
				));
			}
		}

		Ok(())
	}
}

use super::MaterialAssembly as Assembly;

use crate::Material::Material::Struct as Material;
