//! # LibraryStore::Foundation::Spec::Record: the requirement records for this declaration

/// The requirement records for this declaration.
pub fn Fn() -> Vec<Requirement::Type> {
	All::Const
		.iter()
		.map(|Each| {
			Requirement::Type {
				Element: String::from("Store"),

				Expected: Each.Expected.to_string(),

				Gate: Each.Gate.to_string(),

				ID: Each.ID.to_string(),

				Predicate: Each.Predicate.to_string(),

				Source: String::from("plan:Store:Requirement"),

				Status: String::from("Declared"),

				Subject: Each.Subject.to_string(),
			}
		})
		.collect()
}

use super::*;
