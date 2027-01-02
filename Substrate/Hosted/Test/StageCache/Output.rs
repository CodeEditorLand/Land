//! Hosted::Test::StageCache::Output: output state verification
//!
//! ## Contract
//!
//! - `OutputsCurrentAtChecksFilesFileSectionsAndDirectories`: the generic
//!   checker accepts current file, file-section and directory rows, reports
//!   changed/missing states, and returns `Missing` for section/virtual rows
//!   it cannot verify.
//! - `ParallelOutputVerificationMatchesSequentialStates`: thread-scope
//!   parallel `Files_Current_At` verifications equal the sequential states
//!   and `Files_Current(&[])` is `Missing`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Output/OutputsCurrentAtChecksFilesFileSectionsAndDirectories.rs"]
pub mod OutputsCurrentAtChecksFilesFileSectionsAndDirectories;

#[path = "Output/ParallelOutputVerificationMatchesSequentialStates.rs"]
pub mod ParallelOutputVerificationMatchesSequentialStates;
