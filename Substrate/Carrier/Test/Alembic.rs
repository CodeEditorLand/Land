//! # Carrier::Test::Alembic: alembic flow, register, benchmark and Alembic law behavior contracts
//!
//! ## Contract
//!
//! - `AlembicFlow = Container<AlembicFlowSubject>` round-trips
//!   identity/body/slots, validates required slots, preservation witnesses,
//!   ratio laws, typed reuse links and follow-ups, and projects to canonical
//!   TypeDescriptor/Equivalence/Parity rows and A1-A8 LawRows.
//! - `AlembicRegister = Container<AlembicRegisterKind>` is one keyed view over
//!   flows: registration replaces by FlowID, lookup/filters/aggregates work in
//!   Container units, the travel/genetic- distance benchmark is a valid
//!   `ContainerMeasure`-backed value and is monotone when a better flow is
//!   added.
//! - `Seed_Register()` is the procedural Alembic Register: every flow
//!   validates, every Alembic law A1-A8 holds, and
//!   TypeRegistry/TypeGraph/Equivalence/Parity projections validate.
//! - Negative controls: unwitnessed preservation, numerator above denominator,
//!   empty touched restatement, missing reuse link, key mismatch and hidden
//!   unfinished work are refused.
//!
//! ## Limits
//!
//! - Pure typed register/benchmark behavior; persistence and Maintain gates are
//!   follow-ups.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Alembic/Alembic_Flow_Travel_And_Genetic_Distance_Round_Trip.rs"]
mod Alembic_Flow_Travel_And_Genetic_Distance_Round_Trip;

#[path = "Alembic/Alembic_Register_Benchmark_And_Monotonicity.rs"]
mod Alembic_Register_Benchmark_And_Monotonicity;

#[path = "Alembic/Alembic_Seed_Register_Validates_And_Holds_Laws.rs"]
mod Alembic_Seed_Register_Validates_And_Holds_Laws;
