//! Hosted::Test::Scan::Cache::Bind: workspace-root bind, unbind and rebind lifecycle
//!
//! ## Contract
//!
//! - `BindSameRootPreservesProcessCacheAndPersistentRecord`: binding the same
//!   root preserves caches.
//! - `CollectAfterWriteRebindsAcrossWorkspaceRoots`: collect after write
//!   rebinds across workspace roots.
//! - `ParsedAutoBindsWorkspaceRootAndReusesPersistentRecord`: parsed metadata
//!   auto-binds the workspace root.
//! - `TreeDirectoryAutoBindsWorkspaceRootAndReusesPersistentManifest`: tree
//!   directory auto-binds and reuses persisted manifest.
//! - `UnbindKeepsProcessCacheAndStopsPersistentReuse`: unbind keeps process
//!   cache and stops persistent reuse.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Bind/BindSameRootPreservesProcessCacheAndPersistentRecord.rs"]
pub mod BindSameRootPreservesProcessCacheAndPersistentRecord;

#[path = "Bind/CollectAfterWriteRebindsAcrossWorkspaceRoots.rs"]
pub mod CollectAfterWriteRebindsAcrossWorkspaceRoots;

#[path = "Bind/ParsedAutoBindsWorkspaceRootAndReusesPersistentRecord.rs"]
pub mod ParsedAutoBindsWorkspaceRootAndReusesPersistentRecord;

#[path = "Bind/TreeDirectoryAutoBindsWorkspaceRootAndReusesPersistentManifest.rs"]
pub mod TreeDirectoryAutoBindsWorkspaceRootAndReusesPersistentManifest;

#[path = "Bind/UnbindKeepsProcessCacheAndStopsPersistentReuse.rs"]
pub mod UnbindKeepsProcessCacheAndStopsPersistentReuse;
