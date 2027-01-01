//! # LibraryStore::Test::Static::every_family_descriptor_is_well_formed: every family descriptor is well formed
//!
//! ## Contract
//!
//! - `Fn` pins the `every_family_descriptor_is_well_formed` case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("families");

	let Store = Fixture.Store();

	Tabular::Storage::Open::Access::Write::Fn(&Store)
		.expect("creates the scratch store");

	let Families = LibraryStore::Foundation::Family::All::Fn();

	assert!(!Families.is_empty(), "the registry has families");

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for One in Families {
		let Name = One.Name();

		assert!(!Name.is_empty(), "family name");

		assert!(!One.Title().is_empty(), "{Name} title");

		assert!(!One.Field().is_empty(), "{Name} fields");

		assert!(
			One.Check().ends_with("_Consistent"),

			"{Name} check `{}`",

			One.Check()
		);

		assert!(Seen.insert(Name.clone()), "duplicate family `{Name}`");

		assert!((One.Hooks.Count)(&Store).is_ok(), "{Name} count");

		assert!((One.Hooks.IDs)(&Store).is_ok(), "{Name} ids");

		assert!(One.TypeDescriptor().Validate().is_ok(), "{Name} descriptor");
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
