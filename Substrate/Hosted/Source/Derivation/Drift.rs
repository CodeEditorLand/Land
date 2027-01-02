//! # Hosted::Derivation::Drift: declared-artifact freshness and drift verification
//!
//! ## Contract
//!
//! - One engine for every generator/gate freshness check. A producer declares
//!   its `Generator` identity, fresh rendered `Artifact` outputs, owned output
//!   `Scopes`, declared input `DigestRow`s and/or redb `RowSet`s in a
//!   `Declaration::Struct`; `Declaration::Verify::Fn(&Declaration::Struct) ->
//!   Report::Struct` compares that declaration with what is on disk and in the
//!   store without writing anything.
//! - `Input::Digest_Row::Fn` delegates every digest to `Hosted::Digest` (`Tree::File`,
//!   `Tree::Directory`, `Tree::Glob`); byte/text digests use
//!   `Hosted::Digest::Bytes` directly and this module never implements a hash.
//! - `Finding::Kind::Enum` is the closed finding vocabulary: `StaleInput`, `MissingInput`,
//!   `ExtraInput`, `StaleOutput`, `MissingOutput`, `ExtraOutput`, `StaleRows`,
//!   `MissingRows`, `ExtraRows`, `FindingError`, `CertificateProblem`,
//!   `CertificateDrift`. `Finding::Struct { Kind, Subject, Detail, Regen }` is the one
//!   drift finding shape; every finding is error-severity and carries the exact
//!   regeneration command from the declaration's `Generator.Regen`.
//! - Output verification: a missing file is `MissingOutput`, differing bytes
//!   are `StaleOutput` with committed/fresh byte counts, and any file below a
//!   declared output `Scope` (a root-relative directory or glob) that the fresh
//!   derivation did not declare is `ExtraOutput`.
//! - Input verification: declared `DigestRow`s are re-digested through
//!   `Hosted::Digest::Tree`; missing/unreadable/changed rows report
//!   `MissingInput`/`StaleInput` and a recorded-missing row that now exists is
//!   `ExtraInput`. `Symbolic` rows are never compared.
//! - Row verification: a `RowSet::Struct` declares a redb table name, the expected
//!   fresh rows (`Key -> canonical row text`) and the actual rows read from
//!   `Target/Knowledge.redb`. Keys missing from the store are `MissingRows`,
//!   keys with a different `Hosted::Digest::Bytes` value digest are
//!   `StaleRows`, and store keys the fresh derivation does not produce are
//!   `ExtraRows`. `RowSet::Struct::Digest` is the sorted `Key NUL value-digest LF`
//!   digest of one row map.
//! - Certificate verification (`Certificate::Verify_Certificate::Fn`): parse the
//!   committed `Land.Certificate/1` artifact, run `Hosted::Certificate::{Verify, Fresh,
//!   Verify_Authority}` and compare its canonical bytes rendered through the
//!   shared `Hosted::Provenance::Emit::JSON` owner with the fresh engine
//!   certificate. A mismatch is `CertificateDrift`; structural, freshness and
//!   authority problems are `CertificateProblem`.
//!   `Certificate::Verify_Certificate_With::Fn` accepts a row resolver for
//!   generators whose digest convention is owned by the generator (for example
//!   KnowledgeDCE's composite `Glob` rows or `Target/Knowledge.redb#<Section>`
//!   inputs) and otherwise behaves identically.
//! - `Declaration::Verify_With::Fn` threads the same row resolver through
//!   declared input rows and the committed certificate; `Declaration::Verify::Fn`
//!   is `Verify_With` with the canonical tree resolver. Generators whose rows use
//!   a non-canonical digest convention (for example
//!   `Target/Knowledge.redb#<Section>` rows) pass their resolver through
//!   `Verify_With`.
//! - Cached certificate verification:
//!   `Certificate::Certificate_Verification_Identity::Fn` folds the committed
//!   certificate content digest, the fresh emitted certificate digest, the
//!   current input/output Merkle section roots through
//!   `Hosted::Certificate::Current_Section_Root` and the authority/policy
//!   vocabulary; `Certificate::Verify_Certificate_Cached::Fn`,
//!   `Declaration::Verify_With_Cached::Fn` and `Declaration::Verify_Cached::Fn`
//!   consult a caller-supplied `Certificate::Certificate_Outcome_Cache::Trait` (the
//!   Maintain `Validate::Certificate` wrapper implements it over the one shared
//!   `Validate::Incremental` ledger), return no finding on a prior pass of the
//!   exact identity, and record only a zero-finding verification. The committed
//!   certificate is parsed through the shared persistent
//!   `Hosted::Scan::File::Parsed` cache and its content digest through the
//!   persistent stamp-validated file-digest owner, so an unchanged certificate
//!   needs no JSON parse or byte read across runs.
//! - `Machine::Check` and `Artifact::Check_Artifacts::Fn` share
//!   `Artifact::Compare_Outputs::Fn`, so engine checks and generator gates use the
//!   same byte comparison.
//! - `MUST NOT` write files, rows or certificates; gates stay read-only.
//!
//! ## Limits
//!
//! - Does not run semantic invariants or derive outputs: the owning domain
//!   still computes its typed value, invariants and error findings; pass those
//!   error findings through `Declaration::Struct::With_Findings` for uniform
//!   reporting.
//! - `RowSet::Verify_Rows::Fn` compares caller-supplied expected/actual maps;
//!   reading `Target/Knowledge.redb` stays with `Store::Derived::Read` in the
//!   caller.
//! - `Certificate::Fresh::Fn` re-hashes `File`/`Directory`/`Glob`/`Section` rows;
//!   `Symbolic` rows are skipped by design.
//!
//! ## Hierarchy
//!
//! - `Finding`: `Kind` (`Enum` with `As_Str` and `ImplDisplay` leaves) and
//!   `Finding` (`Struct` with `New` and `ImplDisplay` leaves).
//! - `Artifact`: `State`, `ArtifactState`, `Compare_Outputs` (with `Compare_One`
//!   helper), `Check_Artifacts`, `Verify_Text`, `Verify_Outputs` (with
//!   `Scope_Files` helper).
//! - `Input`: `Digest_Row`, `Verify_Inputs`, `Verify_Inputs_With`.
//! - `RowSet`: `RowSet` (`Struct` with `New`, `With_Expected`, `With_Actual`,
//!   `Digest`, `Expected_Digest` and `Actual_Digest` method leaves), `Verify_Rows`
//!   (with `Verify_Row_Set` helper).
//! - `Certificate`: `Certificate_Outcome_Cache`, `Verify_Certificate`,
//!   `Verify_Certificate_With`, `Verify_Certificate_Cached`,
//!   `Certificate_Verification_Identity` (with `Persistent_File_Digest` helper).
//! - `Declaration`: `Declaration` (`Struct` with `New` and `With_*` method
//!   leaves), `Verify`, `Verify_With`, `Verify_With_Cached`, `Verify_Cached`
//!   and the `Verify_Pre_Certificate` and `Artifact_Label` helpers.
//! - `Report`: `Report` (`Struct` with `Is_Fresh`, `Messages` and `Into_Result`
//!   method leaves).
//! - `Test`: one leaf per original unit test with `Scratch`, `Sample` and
//!   `Memory_Cache` fixtures.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Artifact;

pub mod Certificate;

pub mod Declaration;

pub mod Finding;

pub mod Input;

pub mod Report;

pub mod RowSet;

#[cfg(test)]
mod Test;
