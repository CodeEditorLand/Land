//! # LibraryStore::Test::Channel::reach_pairs_named_and_target_named_channels_with_services: reach pairs named and target named channels with services
//!
//! ## Contract
//!
//! - `Fn` pins the `reach_pairs_named_and_target_named_channels_with_services`
//!   case as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Contract::Channel::Reach::Fn(
			&vec![
				Channel_Row(
					"download",

					"",

					"new DownloadServiceChannel(downloadService)",
				),

				Channel_Row("checksum", "IChecksumService", "checksumChannel"),

				Channel_Row("encryption", "", "encryptionChannel"),

				Channel_Row("other", "", "nothing"),
			],

			&vec![
				Service_Row(
					"downloadService",

					"IDownloadService",

					"vs/download.ts"
				),

				Service_Row(
					"checksumService",

					"IChecksumService",

					"vs/checksum.ts"
				),

				Service_Row(
					"encryptionService",

					"IEncryptionService",

					"vs/encryption.ts",
				),
			]
		),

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

use crate::Support::Contract::Channel::{
	Channel_Row::Fn as Channel_Row,
	Service_Row::Fn as Service_Row,
};
