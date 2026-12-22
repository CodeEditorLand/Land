//! The channel reach derivation: which service a channel's handler names.
//!
//! ## Contract
//!
//! - `Channel::Reach(Channels, Services)` MUST pair a channel whose handler
//!   names a service with that row, and an unnamed channel with every service
//!   whose id (6+ chars) appears in the handler target.
//!
//! ## Limits
//!
//! - Test fixture only; no production logic.
//! - Pins the reach derivation.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

fn Channel_Row(ID:&str, Service:&str, Target:&str) -> LibraryStore::Channel::Type {
	LibraryStore::Channel::Type {
		Derivation:String::from("test"),

		ID:String::from(ID),

		Line:Some(1),

		Module:String::from("vs/x.ts"),

		Service:String::from(Service),

		Side:String::from("both"),

		SourceSha256:None,

		Target:String::from(Target),
	}
}

fn Service_Row(ID:&str, Symbol:&str, Module:&str) -> LibraryStore::Service::Type {
	LibraryStore::Service::Type {
		Dependents:0,

		Derivation:String::from("test"),

		ID:String::from(ID),

		Line:Some(1),

		Module:String::from(Module),

		Resolution:LibraryStore::Service::Resolution {
			Evidence:String::from("createDecorator"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from("vs/instantiation.ts"),
		},

		Side:String::from("both"),

		SourceSha256:None,

		Symbol:String::from(Symbol),

		Type:String::new(),
	}
}

#[test]
fn reach_pairs_named_and_target_named_channels_with_services() {
	let Services = vec![
		Service_Row("downloadService", "IDownloadService", "vs/download.ts"),
		Service_Row("checksumService", "IChecksumService", "vs/checksum.ts"),
		Service_Row(
			"encryptionService",
			"IEncryptionService",
			"vs/encryption.ts",
		),
	];

	let Channels = vec![
		Channel_Row(
			"download",

			"",

			"new DownloadServiceChannel(downloadService)",
		),

		Channel_Row("checksum", "IChecksumService", "checksumChannel"),

		Channel_Row("encryption", "", "encryptionChannel"),

		Channel_Row("other", "", "nothing"),
	];

	let Pairs = LibraryStore::Channel::Reach(&Channels, &Services);

	assert_eq!(
		Pairs,

		vec![
			(
				String::from("checksum@vs/x.ts"),

				String::from("checksumService@vs/checksum.ts"),
			),

			(
				String::from("download@vs/x.ts"),

				String::from("downloadService@vs/download.ts"),
			),

			(
				String::from("encryption@vs/x.ts"),

				String::from("encryptionService@vs/encryption.ts"),
			),
		],

		"one pair per channel whose target names a service id or symbol, or \
		 whose id contains the service id stem"
	);
}
