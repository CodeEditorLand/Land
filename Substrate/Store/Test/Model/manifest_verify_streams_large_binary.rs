//! # LibraryStore::Test::Model::manifest_verify_streams_large_binary: manifest verify streams large binary
//!
//! ## Contract
//!
//! - `Fn` pins the `manifest_verify_streams_large_binary` case as authored.

#[test]
fn Fn() {

	let File = Scratch("manifest-verify-stream");

	let Capabilities = LibraryStore::Contract::Capability::Defaults();

	let Routes = LibraryStore::Contract::Route::Defaults();

	let Headless = LibraryStore::Contract::Composition::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Headless")
		.expect("Headless composition");

	let Manifest = LibraryStore::Build::Manifest::Derive::Fn(
		&Headless,

		&Capabilities,

		&Routes,
	);

	let Clean = |Skip_Route:Option<&str>| {
		let mut Text = String::new();

		for Item in &Manifest.Included {
			if let Some(Rest) = Item.strip_prefix("route:") {
				if Skip_Route.is_some_and(|Each| Item.as_str() == Each) {
					continue;
				}

				Text.push_str(Rest.split('|').next().unwrap_or(""));

				Text.push(' ');
			}
		}

		for Capability in &Capabilities {
			if Manifest
				.Included
				.iter()
				.any(|Each| *Each == format!("cap:{}", Capability.ID))

			{
				for Token in &Capability.Tokens {
					Text.push_str(Token);

					Text.push(' ');
				}
			}
		}

		Text
	};

	let Filler = |Size:usize| vec![b'#'; Size];

	let mut Bytes = Filler(64 * 1024 - 3);

	Bytes.extend_from_slice(Clean(None).as_bytes());

	Bytes.extend_from_slice(&Filler(2 * 64 * 1024));

	std::fs::write(&File, &Bytes).expect("writes large clean probe");

	let Report = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&File,
	)
	.expect("verifies large clean binary");

	assert!(Report.Clean(), "clean large binary must pass: {Report:?}");

	assert_eq!(Report.Binary_Bytes, Bytes.len() as u64);

	let Leak = "CloseDocument";

	let mut Leaking = Filler(64 * 1024 - 4);

	Leaking.extend_from_slice(Leak.as_bytes());

	Leaking.extend_from_slice(&Filler(64 * 1024));

	std::fs::write(&File, &Leaking).expect("writes leaking probe");

	let Report = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&File,
	)
	.expect("verifies leaking binary");

	assert!(
		Report.Forbidden_Hits.iter().any(|Each| Each == Leak),

		"token spanning a chunk boundary must be named: {Report:?}"
	);

	assert_eq!(Report.Binary_Bytes, Leaking.len() as u64);

	let Tokens:Vec<String> = vec![
		String::from(Leak),

		String::from("AbsentToken"),

		String::from("sky://command/execute"),

		String::new(),
	];

	let Reference:Vec<String> = Tokens
		.iter()
		.filter(|Token| {
			!Token.is_empty()

				&& Leaking.windows(Token.len()).any(|Each| Each == Token.as_bytes())
		})
		.cloned()
		.collect();

	assert_eq!(
		LibraryStore::Build::Manifest::Scan_Binary::Fn(&File, &Tokens)
			.expect("scans large binary"),

		Reference
	);

	let First_Route = Manifest
		.Included
		.iter()
		.find(|Each| Each.starts_with("route:"))
		.cloned()
		.expect("included route");

	let mut Missing = Filler(64 * 1024 - 5);

	Missing.extend_from_slice(Clean(Some(First_Route.as_str())).as_bytes());

	Missing.extend_from_slice(&Filler(64 * 1024));

	std::fs::write(&File, &Missing).expect("writes missing probe");

	let Report = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&File,
	)
	.expect("verifies missing binary");

	assert!(
		Report.Missing_Included.iter().any(|Each| Each == &First_Route),

		"missing included route must be named: {Report:?}"
	);

	let Absent = Scratch("manifest-verify-stream-absent");

	let Error = LibraryStore::Build::Manifest::Verify::Fn(
		&Manifest,

		&Capabilities,

		&Absent,
	)
	.expect_err("missing binary refused");

	let Prefix = format!("{}: ", Absent.display());

	assert!(
		Error.starts_with(Prefix.as_str()),

		"error must keep path context, got: {Error}"
	);
}

use crate::Support::Shared::Scratch::Fn as Scratch;
