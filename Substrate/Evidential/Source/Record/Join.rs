//! # Evidential::Record::Join: join a record and its fields with tabs

use crate::Field::Clean;

/// Join a record and its fields with tabs.
pub fn Fn(Record:&str, Field:&[&str]) -> String {
	let mut Out = String::from(Record);

	for Each in Field {
		Out.push('\t');

		Out.push_str(&Clean::Fn(Each));
	}

	Out
}
