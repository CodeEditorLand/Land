//! # LibraryStore::Knowledge::ProducedBy::Record: record one producer edge: digest the producing binary from its bytes and keep the variant's lock digest

/// Record one producer edge: digest the producing binary from its bytes and
/// keep the variant's lock digest. The id is `Artifact/Producer`; a second
/// record for the same pair replaces the first, and the other rows survive.
pub fn Fn(
	Store: &std::path::Path,

	Artifact: &str,

	Producer: &str,

	Profile: &str,

	Binary: &std::path::Path,

	Lock_Digest: &str,
) -> Result<Type, String> {
	let Row = Type {
		Artifact: Artifact.to_string(),

		Binary_Digest: crate::Runtime::Publish::Digest::Fn(Binary)?,

		ID: format!("{Artifact}/{Producer}"),

		Lock_Digest: Lock_Digest.to_string(),

		Producer: Producer.to_string(),

		Profile: Profile.to_string(),
	};

	let mut Rows = match Store.is_file() {
		true => Read(Store)?,

		false => Vec::new(),
	};

	match Rows.iter().position(|Each| Each.ID == Row.ID) {
		Some(At) => {
			Rows[At] = Row.clone();
		},

		None => {
			Rows.push(Row.clone());
		},
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Rows, |Each| Each.ID.clone());

	Write(Store, &Rows)?;

	Ok(Row)
}

use super::*;
