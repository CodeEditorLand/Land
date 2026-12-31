//! # TestSupport::Stage: shared Hosted stage-cache marker fixtures
//!
//! ## Contract
//!
//! - `Marker_For::Fn(<Root>, <Namespace>, <Name>) -> Option<(Identity,
//!   Marker)>` reads the one recorded stage marker from the shared
//!   `Hosted::Stage::Cache::Manager_Of(<Root>)` manager entry and rebuilds its
//!   identity from the entry key and marker generator.
//! - `Marker_Count::Fn(<Root>, <Namespace>, <Name>) -> usize` counts recorded
//!   stage markers for that namespace/name pair.
//! - `Bumped_Generator::Fn`, `Bumped_Configuration::Fn`, `Bumped_Input::Fn`
//!   clone an identity with the named component suffixed `+next`, proving the
//!   probe explains a changed generator, configuration or input.
//! - `Probe_Why::Fn(<Root>, <Identity>, <Outputs_Current>)` probes
//!   `Hosted::Stage::Cache::Probe` through the shared manager and returns
//!   `(Cache_Status, Why_Rebuilt)`.
//! - `Capture::{All::Fn, Guard::Install, Clear::Fn, Last::Fn}` install the
//!   Hosted stage record sink for one test binary, clear the capture list, read
//!   the last captured record for a stage and project captured records into
//!   canonical `Carrier::Container<StageRecordKind>` rows through
//!   `Capture::Rows::Fn`.
//!
//! ## Limits
//!
//! - Requires the optional `Hosted` feature; the default TestSupport build
//!   stays dependency-light (serde/serde_json only).
//! - Reads and probes only; never records, evicts or writes cache state.

#[path = "Stage/Bumped_Configuration.rs"]
pub mod Bumped_Configuration;

#[path = "Stage/Bumped_Generator.rs"]
pub mod Bumped_Generator;

#[path = "Stage/Bumped_Input.rs"]
pub mod Bumped_Input;

#[path = "Stage/Capture.rs"]
pub mod Capture;

#[path = "Stage/Marker_Count.rs"]
pub mod Marker_Count;

#[path = "Stage/Marker_For.rs"]
pub mod Marker_For;

#[path = "Stage/Probe_Why.rs"]
pub mod Probe_Why;
