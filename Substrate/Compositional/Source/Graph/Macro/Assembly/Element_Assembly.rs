//! # Graph::Macro::Assembly::Element_Assembly: Element_Assembly

#[macro_export]
macro_rules! Element_Assembly {

	(
		Name: $Name:literal,

		Materials: [ $( ( $Material:literal, $Division:ident, $Operation:literal, $Input:literal, $Output:literal ) ),* $(,)? ],

		Requires: [ $($Require:literal),* $(,)? ],

		Provides: [ $($Provide:literal),* $(,)? ] $(,)?
	) => {
		/// The materials this Element implements.
		pub fn Materials() -> Vec<Composite::Material::Material::Struct> {
			$(
				const _: () = assert!(
					Composite::Vocabulary::Catalogue::Division::CatalogueDivision::$Division.Valid_Operation($Operation),

					"material Operation is outside its Division"
				);
			)*

			vec![
				$( Composite::Material::Material::New::Fn(
					$Material,

					Composite::Vocabulary::Catalogue::Division::CatalogueDivision::$Division,

					$Operation,

					$Input,

					$Output,
				) ),*
			]
		}

		/// The Division/Operation address of each material.
		pub fn Addresses() -> Vec<String> {
			Composite::Material::Addresses::Fn(&Materials())
		}

		/// One qualified provider per material: the Element's own implementation
		/// of each Division/Operation it declares.
		pub fn Providers() -> Vec<Composite::Material::Provider::Provider::ProviderProvider> {
			let Element = $Name;

			Materials()
				.into_iter()
				.filter_map(|Each| {
					let Address = Composite::Material::Material::Address::Fn(&Each)?;

					let Evidence = format!("material:{}", Composite::Material::Material::Digest::Fn(&Each));

					Some(Composite::Material::Provider::Provider::ProviderProvider::New(
						&format!("{Element}.{}", Each.Body.Name),

						&Address,

						&format!("{Element}::{}", Each.Body.Name),

						Composite::Material::Provider::Qualification::ProviderQualification::New(&Address, &Evidence),
					))
				})
				.collect()
		}

		/// The Element's assembly over its materials.
		pub fn Declaration() -> Composite::Material::Assembly::MaterialAssembly {
			Composite::Material::Assembly::MaterialAssembly::From_Materials(
				$Name,

				&Materials(),

				&[$($Require),*],

				&[$($Provide),*],
			)
		}

		/// Fold the assembly into a Connective graph row and validate it.
		pub fn Graph() -> Result<$crate::Graph::Structure::Connective::Struct, String> {
			let Declaration = Declaration();

			let Materials = Materials();

			let Provider_Pairs:Vec<(String, String)> = Providers()
				.into_iter()
				.zip(Materials.iter().cloned())
				.map(|(Each, Material)| (Each.Name, Material.Body.Name))
				.collect();

			let Out = $crate::Graph::Fold::Assembly_Graph::Fn(
				&Declaration.Name,

				&Declaration.Materials,

				&Declaration.Requires,

				&Declaration.Provides,

				&Provider_Pairs,
			)
			.map_err(|Why| Why.Text())?;

			$crate::Graph::Structure::Connective::Validate::Fn(&Out)?;

			Ok(Out)
		}
	};
}
