//! # LibraryStore::Test::Host::hosts_and_entries_round_trip_on_a_scratch_store: hosts and entries round trip on a scratch store
//!
//! ## Contract
//!
//! - `Fn` pins the `hosts_and_entries_round_trip_on_a_scratch_store` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Host::Host::Fn as Host;
use crate::Support::Interface::Host::Entry::Fn as Entry;

#[test]
fn Fn() {
	let Fixture = Fixture::New("round");

	let Store = Fixture.Store();

	LibraryStore::Interface::Host::Write(&Store, &LibraryStore::Interface::Host::Defaults())
		.expect("writes hosts");

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&Store,
		&LibraryStore::Interface::Host::Declaration::Entry::Defaults(),
	)
	.expect("writes host entries");

	let Hosts = LibraryStore::Interface::Host::Read(&Store).expect("reads hosts");

	assert_eq!(Hosts.len(), 5, "five host adapters");

	assert!(
		Hosts.iter().any(|Each| {
			Each.ID == "Tauri" && Each.FrontendDist == "Target/frontend"
		}),
		"the disk Tauri host embeds the frontend for the localhost plugin"
	);

	assert!(
		Hosts.iter().any(|Each| {
			Each.ID == "Tauri-Embed" && Each.FrontendDist == "Target/frontend"
		}),
		"the embedded Tauri host names its frontend directory"
	);

	assert!(
		Hosts.iter().any(|Each| {
			Each.ID == "Tauri-Server"
				&& Each.FrontendDist.starts_with("http://")
		}),
		"the server Tauri host loads a URL and embeds no frontend"
	);

	let Entries =
		LibraryStore::Interface::Host::Declaration::Entry::Read(&Store).expect("reads host entries");

	assert!(Entries.len() > 10, "entries for every host");

	for One in &Hosts {
		assert!(
			Entries.iter().any(|Each| Each.Host == One.ID),
			"host `{}` has an entry",
			One.ID
		);
	}

	for One in &Entries {
		assert!(
			matches!(One.Mode.as_str(), "Disk" | "Embed"),
			"entry `{}` has a known mode",
			One.From
		);
	}
}
