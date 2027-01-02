//! # Hosted::Platform::Process::Verify: verified stale-owner vocabulary, pure matching helpers and ownership classification
//!
//! ## Contract
//!
//! - `Expected::Struct`: the verified-owner description: required `Image`
//!   basename, required `Command_Line_Fragments` (all must occur), and required
//!   `Created_Before` epoch-millisecond upper bound (the candidate must have
//!   been created strictly before it; callers pass
//!   `Native::Current_Created_At::Fn()` of the host so a concurrent or newer
//!   instance is never stale).
//! - `Observed::Struct`: one process identity snapshot (`Image`,
//!   `Command_Line`, `Created_At` epoch milliseconds, any of which may be
//!   missing when the process cannot be queried); `Observed::Struct::Missing`
//!   builds the all-missing snapshot.
//! - `Verdict::Enum`: the ownership decision for one observed process: `Stale`
//!   (matches every check and may be terminated), `Self_Process` (the host
//!   PID), `Unverified` (a required identity field is missing or the expected
//!   description is empty; leave running), `Foreign_Image`,
//!   `Foreign_Command_Line` or `Newer_Than_Bound`.
//! - `Classify::Fn(&Observed, &Expected, Self_PID, Ignore_Case) -> Verdict`:
//!   pure ownership decision. `Self_Process` for the host PID; `Unverified` for
//!   a missing image, missing command line when fragments are required, missing
//!   creation time or empty expected image; `Foreign_Image` for another image
//!   basename; `Foreign_Command_Line` when a required fragment is absent;
//!   `Newer_Than_Bound` when the process was created at or after
//!   `Created_Before`; only a process passing every check is `Stale`.
//! - Pure helpers `File_Name::Fn`, `Image_Matches::Fn`, `Contains_Fragment::Fn`
//!   and `Command_Line_Matches::Fn` carry the classification/ownership logic
//!   with no OS calls so they can be compiled and tested in isolation.
//!
//! ## Limits
//!
//! - `Observe` cannot verify protected processes or processes whose command
//!   line/creation time is unreadable; those are `Unverified` and never
//!   terminated.
//!
//! Schema index: this file declares its children; `Expected`, `Observed`,
//! `Verdict` and `Classify` are the verified-owner decision vocabulary and
//! `File_Name`, `Image_Matches`, `Contains_Fragment`, `Command_Line_Matches`
//! are its pure helpers.

pub mod Classify;

pub mod Command_Line_Matches;

pub mod Contains_Fragment;

pub mod Expected;

pub mod File_Name;

pub mod Image_Matches;

pub mod Observed;

pub mod Verdict;
