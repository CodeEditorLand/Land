//! # Hosted::Test::Behavior::File::Canonical_Keeps_Reserved_Verbatim_Path: reserved-name verbatim preservation
//!
//! ## Contract
//!
//! - `File::Reads::Canonical::Fn` MUST keep the verbatim prefix on a Windows reserved
//!   device name with more than one extension (`CON.tar.gz`).

/// `File::Reads::Canonical::Fn` keeps the verbatim prefix on a multi-dot reserved
/// device name.
#[test]
fn Fn() {
	#[cfg(windows)]
	{
		let Root = crate::Support::Root::Fn("HostedCanonicalReserved");

		let Plain = Root.join("CON.tar.gz");

		let Verbatim =
			std::path::PathBuf::from(format!("\\\\?\\{}", Plain.display()));

		std::fs::write(&Verbatim, b"x").expect("write verbatim reserved file");

		let At = Hosted::File::Reads::Canonical::Fn(&Verbatim);

		assert!(
			At.to_string_lossy().starts_with("\\\\?\\"),
			"reserved multi-dot name lost its verbatim prefix: {At:?}"
		);

		let _ = std::fs::remove_file(&Verbatim);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
