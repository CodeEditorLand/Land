//! Hosted::Test::Scan::Tree: directory manifests, globs, size and fingerprints
//!
//! ## Contract
//!
//! - `DirectoryDigestTracksChangedAndRemovedFiles`: directory digest,
//!   manifest and persistence tracking.
//! - `DirectoryIgnoresChangesInsideSkippedDirectories`: changes inside
//!   skipped directories are ignored.
//! - `DirectoryIncludesHiddenFiles`: directory includes dot-prefixed files.
//! - `DirectoryWithOnlySkippedFilesDigestsEmptyBytes`: directory with only
//!   skipped files digests empty bytes.
//! - `EmptyDirectoryDigestsEmptyBytesWhileEmptyGlobIsEmpty`: empty directory
//!   digest and empty glob semantics.
//! - `FingerprintOfTracksTreeChanges`: tree fingerprint tracks content
//!   changes.
//! - `GlobMatchesCanonicalRowsAndSizeWalksSharedFiles`: glob matching over
//!   canonical rows and shared-walker size.
//! - `LargeTreeManifestMatchesCanonicalRowsAndStreamsBoundedFiles`: large
//!   tree manifest through bounded file streaming.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Tree/DirectoryDigestTracksChangedAndRemovedFiles.rs"]
pub mod DirectoryDigestTracksChangedAndRemovedFiles;

#[path = "Tree/DirectoryIgnoresChangesInsideSkippedDirectories.rs"]
pub mod DirectoryIgnoresChangesInsideSkippedDirectories;

#[path = "Tree/DirectoryIncludesHiddenFiles.rs"]
pub mod DirectoryIncludesHiddenFiles;

#[path = "Tree/DirectoryWithOnlySkippedFilesDigestsEmptyBytes.rs"]
pub mod DirectoryWithOnlySkippedFilesDigestsEmptyBytes;

#[path = "Tree/EmptyDirectoryDigestsEmptyBytesWhileEmptyGlobIsEmpty.rs"]
pub mod EmptyDirectoryDigestsEmptyBytesWhileEmptyGlobIsEmpty;

#[path = "Tree/FingerprintOfTracksTreeChanges.rs"]
pub mod FingerprintOfTracksTreeChanges;

#[path = "Tree/GlobMatchesCanonicalRowsAndSizeWalksSharedFiles.rs"]
pub mod GlobMatchesCanonicalRowsAndSizeWalksSharedFiles;

#[path = "Tree/LargeTreeManifestMatchesCanonicalRowsAndStreamsBoundedFiles.rs"]
pub mod LargeTreeManifestMatchesCanonicalRowsAndStreamsBoundedFiles;
