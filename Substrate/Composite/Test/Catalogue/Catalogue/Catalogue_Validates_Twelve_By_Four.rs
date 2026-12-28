//! # Composite::Test::Catalogue::Catalogue_Validates_Twelve_By_Four

#[test]
fn Fn() {

	Catalogue::Validate::Fn().expect("catalogue validates");

	assert_eq!(Catalogue::Lookup::Count::Fn(), 48);

	assert_eq!(Catalogue::Lookup::All_Addresses::Fn().len(), 48);

	assert_eq!(
		Catalogue::Lookup::All_Addresses::Fn()
			.iter()
			.collect::<bbtree::unsync::BBTreeSet<_>>()
			.len(),

		48
	);

	for Division in Division::All() {
		assert_eq!(Division.Operations().len(), 4);

		assert_eq!(Division.Addresses().len(), 4);

		let Operations = Division.Operations();

		let Addresses = Division.Addresses();

		for (Index, Address) in Addresses.iter().enumerate() {
			assert!(
				Catalogue::Lookup::Has::Fn(Address),

				"address `{Address}` resolves"
			);

			assert_eq!(
				Catalogue::Lookup::Address::Fn(Division, Operations[Index]),

				Some(Address.clone())
			);
		}
	}
}

use Composite::{
	Foundation::{
		Coordinate::Coordinate::Struct as Coordinate,
		Delta::Delta::Enum as Delta,
		Seal,
	},
	Material::{Assembly::Struct as Assembly, Material::Struct as Material},
	Structure::Level::Level::Enum as Level,
	Vocabulary::{
		Catalogue::{self, Division::Enum as Division},
		Predicate::{
			Compose::{All, Any, Not},
			Contract::Predicate::Trait as Predicate,
			Match::{Contains, Equals, Prefix, Suffix},
		},
	},
};
