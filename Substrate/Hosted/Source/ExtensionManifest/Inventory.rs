//! # Hosted::ExtensionManifest::Inventory: the one built-in extension inventory predicate family
//!
//! ## Contract
//!
//! - `IsDeniedDirectory::Fn(Name, Deny)`: true when `Name` is a top-level
//!   directory the scanner never treats as an extension; the policy list is
//!   owned by the caller (`Common::Probe::ExtensionScan::Deny::DenyList`).
//! - `IsTestOnlyExtension::Fn(Name, TestOnly)`: true when `Name` is a
//!   test-harness-only extension directory; the policy list is owned by the
//!   caller (`Common::Probe::ExtensionScan::Deny::TestOnlyExtensions`).
//! - `IsIncludedBuiltin::Fn(Directory, Excluded, Deny, TestOnly,
//!   IncludeTestOnly)`: true when the built-in directory belongs to the scanned
//!   inventory under the launch's test-extension policy (not hidden, not
//!   denied, not excluded and test-only only when `IncludeTestOnly`).
//! - `IsShippedBuiltin::Fn(Directory, Excluded, Deny, TestOnly)`: the Test-off
//!   default of `IsIncludedBuiltin::Fn`.
//!
//! ## Limits
//!
//! - Pure membership checks over caller-supplied policy lists; the policy
//!   tables stay owned by `Common::Probe::ExtensionScan::Deny` and the build's
//!   excluded-extension set.

pub mod IsDeniedDirectory;

pub mod IsIncludedBuiltin;

pub mod IsShippedBuiltin;

pub mod IsTestOnlyExtension;
