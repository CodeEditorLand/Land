//! # Hosted::Test::Behavior::File::Canonical_Drops_Windows_Verbatim_Prefix: verbatim prefix removal
//!
//! ## Contract
//!
//! - `File::Canonical::Fn` MUST drop a Windows `\\?\` verbatim disk prefix and
//!   MUST still fall back to the original path when canonicalisation fails.

/// `File::Canonical::Fn` drops a Windows verbatim disk prefix and falls back
/// to the original path when canonicalisation fails.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn("HostedCanonical");

	let At = Hosted::File::Canonical::Fn(&Root);

	#[cfg(windows)]
	{
		assert!(
			!At.to_string_lossy().starts_with("\\\\?\\"),

			"canonical path kept a verbatim prefix: {At:?}"
		);
	}

	#[cfg(not(windows))]
	{
		assert_eq!(At, std::fs::canonicalize(&Root).expect("canonical"));
	}

	let Missing = Root.join("missing");

	assert_eq!(Hosted::File::Canonical::Fn(&Missing), Missing);

	let _ = std::fs::remove_dir_all(&Root);
}
