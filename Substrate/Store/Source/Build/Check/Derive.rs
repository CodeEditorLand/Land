//! # LibraryStore::Build::Check::Derive

pub fn Fn() -> Vec<Type> {

	crate::Foundation::Family::All::Fn()
		.into_iter()
		.map(|Each| {
			Type {
				ID:Each.Check.to_string(),

				Message:Each.Message.to_string(),

				Reads:Each.Reads.iter().map(|One| One.to_string()).collect(),

				Severity:String::from("Error"),

				Subject:Each.Subject.to_string(),
			}
		})
		.collect()
}

use super::*;
