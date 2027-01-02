//! # Composite::Test::Round::Catalogue_Resolves_Every_Address: catalogue resolves every address

#[test]
fn Fn() {
	let Addresses =
		Composite::Vocabulary::Catalogue::Lookup::All_Addresses::Fn();

	assert_eq!(Addresses.len(), 48);

	assert_eq!(Composite::Vocabulary::Catalogue::Lookup::Count::Fn(), 48);

	for Address in &Addresses {
		assert!(Composite::Vocabulary::Catalogue::Lookup::Has::Fn(Address));

		assert!(
			Composite::Vocabulary::Catalogue::Lookup::Resolve::Fn(Address)
				.is_some()
		);
	}

	let Division =
		Composite::Vocabulary::Catalogue::Division::CatalogueDivision::Find(
			"Archive",
		)
		.expect("division");

	assert_eq!(Division.Number(), "03");

	assert_eq!(Division.Operations().len(), 4);

	assert_eq!(Division.Addresses().len(), 4);

	assert!(Division.Has_Operation(Division.Operations()[0]));

	assert!(
		Composite::Vocabulary::Catalogue::Lookup::Address::Fn(
			Division,
			Division.Operations()[0]
		)
		.is_some()
	);

	assert_eq!(
		Composite::Vocabulary::Catalogue::Division::CatalogueDivision::From_Number("03"),

		Some(Division)
	);

	assert_eq!(
		Composite::Vocabulary::Catalogue::Division::CatalogueDivision::From_Number("99"),

		None
	);
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::Struct as Coordinate,
		Delta::Delta::DeltaDelta as Delta,
		Seal,
	},
	Material::{
		Assembly::MaterialAssembly as Assembly,
		Material::Struct as Material,
	},
	Structure::Level::Level::LevelLevelEnum as Level,
	Vocabulary::{
		Catalogue::Division::CatalogueDivision as Division,
		Predicate::{
			Compose::Not,
			Contract::Predicate::ContractPredicateTrait as Predicate,
			Match::{Contains, Equals, Prefix},
		},
	},
};
