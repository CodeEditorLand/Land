//! # Spatial::Query::Row: the row traits a query reads
//!
//! ## Contract
//!
//! - `Path_Row::Trait` exposes `ID` and `Path`.
//! - `Link_Row::Trait` exposes `Target`.
//! - `Keyed_Row::Trait` exposes `Key` and `Value`.
//!
//! ## Limits
//!
//! - Trait contracts only; concrete S2 row families live in `Store`.

pub mod Keyed_Row;

pub mod Link_Row;

pub mod Path_Row;
