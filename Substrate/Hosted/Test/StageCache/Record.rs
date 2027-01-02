//! Hosted::Test::StageCache::Record: recording, content-addressed objects and worktree restore
//!
//! ## Contract
//!
//! - `RecordRefusesAMarkerFromAnotherIdentity`: a marker built for another
//!   identity is refused and never becomes a hit.
//! - `RecordStoresDirectoryManifestAndRestoresAnotherWorktreeRoot`: a
//!   directory output is stored as its verified
//!   `Hosted::Digest::Tree::Manifest` at `trees/<tree-digest>` plus child
//!   file objects; another worktree root misses on `Probe` and is repaired to
//!   a `Hit` by `Probe_Restore`; a tampered page is repaired; a stale extra
//!   file, corrupt child object or corrupt manifest never hits; re-recording
//!   heals both objects.
//! - `RecordStoresFileSectionSelectorAndRestoresWholeFile`: a `file#Selector`
//!   output is stored and restored as the whole file at the path before `#`,
//!   and a corrupt object never restores.
//! - `RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot`: `Record`
//!   stores verified content-addressed objects; a second worktree root with a
//!   missing output misses on `Probe` and is repaired to a `Hit` by
//!   `Probe_Restore`; a corrupt object never restores, and re-recording heals
//!   it; `Store_Object` refuses non-canonical digests and mismatched bytes.
//! - `RecordStoresSectionBytesAndProbeRestoreUsesSectionHook`: a
//!   `Target/Knowledge.redb#...` section output is stored as verified
//!   canonical bytes; `Probe_Restore` never restores sections without a hook;
//!   `Probe_Restore_With` passes the verified bytes to the section hook and
//!   hits only when the hook restores the section; corrupt objects skip the
//!   hook, mismatched reader bytes store nothing, and virtual derivation
//!   identity rows are never read, stored or restored.
//! - `RecordStreamsLargeFileOutputAndRestoresByteIdentical`: a 200,000-byte
//!   file output is stored as the exact streamed bytes at `objects/<digest>`,
//!   restores byte-identical through `Probe_Restore`, and re-recording heals
//!   a corrupt object from the streamed source.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Record/RecordRefusesAMarkerFromAnotherIdentity.rs"]
pub mod RecordRefusesAMarkerFromAnotherIdentity;

#[path = "Record/RecordStoresDirectoryManifestAndRestoresAnotherWorktreeRoot.rs"]
pub mod RecordStoresDirectoryManifestAndRestoresAnotherWorktreeRoot;

#[path = "Record/RecordStoresFileSectionSelectorAndRestoresWholeFile.rs"]
pub mod RecordStoresFileSectionSelectorAndRestoresWholeFile;

#[path = "Record/RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot.rs"]
pub mod RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot;

#[path = "Record/RecordStoresSectionBytesAndProbeRestoreUsesSectionHook.rs"]
pub mod RecordStoresSectionBytesAndProbeRestoreUsesSectionHook;

#[path = "Record/RecordStreamsLargeFileOutputAndRestoresByteIdentical.rs"]
pub mod RecordStreamsLargeFileOutputAndRestoresByteIdentical;
