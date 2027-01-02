//! # Hosted::ExtensionManifest::Inventory::IsDeniedDirectory: whether a directory is never treated as an extension

/// Whether `Name` is a top-level directory the scanner never treats as an
/// extension. The policy list is owned by the caller
/// (`Common::Probe::ExtensionScan::Deny::DenyList`).
pub fn Fn(Name: &str, Deny: &[&str]) -> bool {
	Deny.iter().any(|Each| *Each == Name)
}
