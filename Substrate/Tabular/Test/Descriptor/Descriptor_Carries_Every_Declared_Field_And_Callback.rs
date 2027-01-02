//! # Tabular::Test::Descriptor::Descriptor_Carries_Every_Declared_Field_And_Callback: descriptor carries every declared field and callback

#[test]
fn Fn() {
	let D = Fixture();

	let At = Path::new("unused.redb");

	assert_eq!(D.Name(), "Error");

	assert_eq!(D.Schema(), "Land.Knowledge.Error/dev");

	assert_eq!(D.Table.name(), "Error");

	assert_eq!(D.Subject(), "Substrate/Store::Foundation::Error");

	assert_eq!(D.Shard(), "Foundation");

	assert_eq!(D.Reads(), vec![String::from("Error")]);

	assert_eq!(D.Message(), "every error names its boundary and code");

	assert_eq!(D.Title(), "Errors");

	assert_eq!(D.Projection(), Some(String::from("errors")));

	assert_eq!(D.Visibility(), "Public");

	assert!(!D.Event());

	assert_eq!(D.Field(), vec![String::from("ID"), String::from("Code")]);

	assert_eq!(D.Check(), "Error_Consistent");

	assert_eq!((D.Hooks.Count)(At).unwrap(), 1);

	assert_eq!((D.Hooks.IDs)(At).unwrap(), vec![String::from("Error/E1")]);

	assert_eq!((D.Hooks.Rows)(At).unwrap().len(), 1);

	assert_eq!(
		(D.Hooks.Eval)(At, "Error/E1").unwrap(),
		Some(String::from("Error Error/E1 code=E1"))
	);

	assert_eq!(
		(D.Hooks.Consistent)(At).unwrap(),
		vec![(String::from("Error/E1"), String::from("bad code"))]
	);

	assert_eq!(D.Key_Mode(), Key_Mode::Summary);

	assert!(D.TypeDescriptor().Validate().is_ok());
}

use std::path::Path;

use redb::TableHandle;
use Tabular::Record::Descriptor::Key_Mode::DescriptorKey_Mode as Key_Mode;

use crate::Support::Fixture::Fn as Fixture;
