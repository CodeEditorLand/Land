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
		assert!(!One.Name.is_empty(), "family name");

		assert!(!One.Title.is_empty(), "{} title", One.Name);

		assert!(!One.Field.is_empty(), "{} fields", One.Name);

		assert!(
			One.Check.ends_with("_Consistent"),

			"{} check `{}`",

			One.Name,

			One.Check
		);

		assert!(Seen.insert(One.Name), "duplicate family `{}`", One.Name);

		assert!((One.Count)(&Store).is_ok(), "{} count", One.Name);

		assert!((One.IDs)(&Store).is_ok(), "{} ids", One.Name);
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
