//! # Hosted::Test::StageCache::Harness::ManagerOf: persistent stage-cache manager
//! under a root
//!
//! ## Contract
//!
//! - `Fn(Root) -> Manager`: a persistent manager rooted at `Root` through
//!   `Manager::New(Root.join("cache"), Policy::Persistent())`.

/// A persistent manager rooted at `Root/cache`.
pub fn Fn(Root: &Path) -> Manager {
	Manager::New(Root.join("cache"), Policy::Persistent())
}

use std::path::Path;

use Hosted::Cache::{Manager::Manager, Policy::CachePolicyRow as Policy};
