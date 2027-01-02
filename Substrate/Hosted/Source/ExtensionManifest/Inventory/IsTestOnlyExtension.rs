//! # Hosted::ExtensionManifest::Inventory::IsTestOnlyExtension: whether a directory is a test-harness-only extension

/// Whether `Name` is a test-harness-only extension directory. The policy list
/// is owned by the caller
/// (`Common::Probe::ExtensionScan::Deny::TestOnlyExtensions`).
pub fn Fn(Name: &str, TestOnly: &[&str]) -> bool {
	TestOnly.iter().any(|Each| *Each == Name)
}
