//! # LibraryStore::Build::Check::Run::Consumer::Host: host adapters have entries and their sources exist
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Host_Has_An_Entry` for a host adapter with no entry, and
//!   `Every_Host_Entry_Points_At_An_Artefact` for an entry whose source address
//!   is absent under the Land root.
//! - `MUST` accept a missing `/serve.js` entry: the Server product places it.
//!
//! ## Limits
//!
//! - Reads the `Host` and `Host_Entry` rows and the filesystem.

/// Host adapters have entries and their sources exist.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every host adapter declares at least one entry, and every entry's source
	// address exists under the Land root.
	{
		let Hosts = S!(crate::Interface::Host::Read(Store) |> Default);

		let Entries = S!(crate::Interface::Host::Declaration::Entry::Read(Store) |> Default);

		let Root = Tabular::Storage::Address::Root::Fn(Store)
			.unwrap_or_else(|_| std::path::PathBuf::from("."));

		for Host in &Hosts {
			if !Entries.iter().any(|Each| Each.Host == Host.ID) {
				Out.push(One(
					"Every_Host_Has_An_Entry",
					&Host.ID,
					"Error",
					"host adapter declares no entry",
				));
			}
		}

		for Entry in &Entries {
			if !Root.join(&Entry.From).exists() {
				// `serve.js` is placed only by the Server product (Rest's
				// Artifact::Server filters it out for static products), so a
				// Node entry naming it is conditional: its absence for a
				// static product is not a broken placement.
				if Entry.From.ends_with("/serve.js") {
					continue;
				}

				Out.push(One(
					"Every_Host_Entry_Points_At_An_Artefact",
					&format!("{}/{}", Entry.Host, Entry.From),
					"Error",
					"host entry source address does not exist under the Land \
					 root",
				));
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::One::Fn as One;
