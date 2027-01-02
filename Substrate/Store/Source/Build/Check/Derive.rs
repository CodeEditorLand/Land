//! # LibraryStore::Build::Check::Derive: derive

pub fn Fn() -> Vec<Type> {
	crate::Foundation::Family::All::Fn()
		.into_iter()
		.map(|Each| {
			Type {
				ID: Each.Check(),

				Message: Each.Message(),

				Reads: Each.Reads(),

				Severity: String::from("Error"),

				Subject: Each.Subject(),
			}
		})
		.collect()
}

use super::*;
