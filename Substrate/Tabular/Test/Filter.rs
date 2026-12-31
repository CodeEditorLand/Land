//! # Tabular::Test::Filter: typed predicate terms over canonical Container rows
//!
//! ## Contract
//!
//! - `Query::Filter::Allows::Fn(<Expr>, <Row>)` MUST parse a boundary
//!   expression into typed `Predicate::Type` terms and evaluate them against
//!   the canonical `Carrier::TypeDescriptor` Container row: closed core slot
//!   labels compare slot text, any other name compares a typed field's
//!   referenced type.
//! - It MUST return `false` for a malformed term: no operator, an empty field
//!   or expected value, an empty term, or an empty expression.
//! - A missing slot/field/facet MUST fail the term for both `=` and `!=`.
//!
//! ## Limits
//!
//! - Covers only flat slot/field/facet terms and the `=`/`!=` operators;
//!   escaping and other operators are not tested.
//! - `Allows` reports refusal as `false` without naming the syntax error.
//!
//! Because: callers rely on malformed expressions failing closed, never
//! silently allowing a row.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

//! Schema index: declares the test leaves under `Filter/`; each leaf owns one
//! test.
#[path = "Filter/Allows_Evaluates_Conjunctions_And_Negations.rs"]
pub mod Allows_Evaluates_Conjunctions_And_Negations;

#[path = "Filter/Allows_Fails_A_Missing_Field_For_Both_Operators.rs"]
pub mod Allows_Fails_A_Missing_Field_For_Both_Operators;

#[path = "Filter/Allows_Refuses_Malformed_Terms_And_Expressions.rs"]
pub mod Allows_Refuses_Malformed_Terms_And_Expressions;

#[path = "Filter/Allows_Compares_Closed_Slots_And_Typed_Facets.rs"]
pub mod Allows_Compares_Closed_Slots_And_Typed_Facets;
