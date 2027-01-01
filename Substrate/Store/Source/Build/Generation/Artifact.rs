//! # LibraryStore::Build::Generation::Artifact: the generic artifact generation machine
//!
//! ## Contract
//!
//! - `Kind`: one artifact kind supplies `Plan(Input) -> Plan`, `Model(Plan) ->
//!   Model` (the typed model text or inventory), `Render(Plan, Model, Current)
//!   -> Text`, `Verify(Plan, Text) -> ()`, `Target(Plan) -> Path` and
//!   `Producer() -> &str`.
//! - `Machine<K>`: the explicit generation lifecycle `Discovered -> Planned ->
//!   Derived -> Rendered -> Validated -> Compared -> Written | Unchanged ->
//!   Verified`, with `Failed` from every working state.
//! - `Plan`, `Model`, `Render`, `Verify` and `Commit`: each advances the
//!   authored `Generation` rows through `Machine::Advance::Fn` and delegates
//!   the artifact work to `Kind`; a transition out of order is refused by the
//!   machine row lookup.
//! - `Commit(DryRun) -> Effect::GenerationEffect`: returns `Write { Path,
//!   Bytes, Producer }` for a changed non-dry run, and `Record { Receipt,
//!   Produced_By }` for an unchanged or dry run; it MUST NOT write (mechanism:
//!   pure return value).
//! - `MUST` keep the artifact kind generic over its input and plan types and
//!   delegate rendering to `Kind` (`tsrs`, Rust or JSON renderers) (mechanism:
//!   associated types and `Kind::Render`).
//! - Refuses an effect with an empty path or producer through
//!   `Effect::GenerationEffect::Validate` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not interpret the returned effect; `Effect::Apply::Fn` owns the
//!   interpretation and the receipt store, and the caller's stage owns
//!   `Hosted::File` and `Eliminate::Stage::Emit`.
//! - Does not choose the artifact kind's provenance banner; `Producer` travels
//!   with the `Write` effect.
//! - Does not compare byte-for-byte on a dry run; `Changed` is the comparison
//!   result and `Unchanged` is the no-write state.
//!
//! Because: Plan, Model, Render, Verify, Diff and Commit are one explicit
//! machine over authored rows, so a new artifact kind is a `Kind`
//! implementation and never a second write decision.

pub mod Kind;

pub mod Machine;

use super::Effect;
