//! # Composite::Foundation::Seal::Canonical: Canonical

use crate::Foundation::Seal::Canonical::Fn as Canonical;

/// Fold text into one canonical line: tabs, newlines and carriage returns
/// become spaces.
pub fn Fn(Value:&str) -> String { Kernel::Identity::Canonical::Fn(Value) }
