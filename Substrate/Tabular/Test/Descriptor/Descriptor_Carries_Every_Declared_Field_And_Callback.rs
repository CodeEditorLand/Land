//! # Tabular::Test::Descriptor::Descriptor_Carries_Every_Declared_Field_And_Callback

#[test]
fn Fn() {
	let D = Fixture();

	let At = Path::new("unused.redb");

	assert_eq!(D.Name, "Error");

	assert_eq!(D.Schema, "Land.Knowledge.Error/dev");

	assert_eq!(D.Table.name(), "Error");

	assert_eq!(D.Subject, "Substrate/Store::Foundation::Error");

	assert_eq!(D.Reads, &["Error"]);

	assert_eq!(D.Message, "every error names its boundary and code");

	assert_eq!(D.Title, "Errors");

	assert_eq!(D.Projection, Some("errors"));

	assert_eq!(D.Visibility, "Public");

	assert!(!D.Event);

	assert_eq!(D.Field, &["Id", "Code"]);

	assert_eq!(D.Check, "Error_Consistent");

	assert_eq!((D.Count)(At).unwrap(), 1);

	assert_eq!((D.IDs)(At).unwrap(), vec![String::from("Error/E1")]);

	assert_eq!((D.Rows)(At).unwrap().len(), 1);

	assert_eq!(
		(D.Eval)(At, "Error/E1").unwrap(),
		Some(String::from("Error Error/E1 code=E1"))
	);

	assert_eq!(
		(D.Consistent)(At).unwrap(),
		vec![(String::from("Error/E1"), String::from("bad code"))]
	);

	assert_eq!(D.Key_Mode, Key_Mode::Summary);
}

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::Count::Fn as Count;
use crate::Support::IDs::Fn as IDs;
use crate::Support::Rows::Fn as Rows;
use crate::Support::Eval::Fn as Eval;
use crate::Support::Consistent::Fn as Consistent;
use crate::Support::Fixture::Fn as Fixture;
