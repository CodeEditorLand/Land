//! # LibraryStore::Test::Cascade::Run: cascade order over Connection edges
//!
//! ## Contract
//!
//! - `Cascade::Run::Fn(<Store>) -> Result` MUST run a `Compose` target in the
//!   step and a `Before` target before the step; both MUST leave a `Key` row.
//! - An `After` edge MUST run after the source step commits.
//! - A failing `After` edge MUST fail the cascade naming the target, while the
//!   source step's reduction MUST remain committed (mechanism: `Result`).
//! - A failing `Compose` edge MUST fail the step naming the target (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Uses two seeded reducers and one edge kind at a time; it does not cover
//!   multiple edges, ordering conflicts or `Order` values above 1.
//! - Scratch files are removed at the end of each test.
//!
//! Because: `After` failures must not roll back the source step, so commit
//! timing is the subject.

#[path = "Run/a_compose_edge_runs_its_target_in_the_step.rs"]
pub mod a_compose_edge_runs_its_target_in_the_step;

#[path = "Run/a_before_edge_runs_its_target_before_the_step.rs"]
pub mod a_before_edge_runs_its_target_before_the_step;

#[path = "Run/an_after_edge_runs_after_the_step_commits.rs"]
pub mod an_after_edge_runs_after_the_step_commits;

#[path = "Run/a_failing_after_edge_keeps_the_source_step_committed.rs"]
pub mod a_failing_after_edge_keeps_the_source_step_committed;

#[path = "Run/a_failing_compose_edge_fails_the_step.rs"]
pub mod a_failing_compose_edge_fails_the_step;
