//! # Cfg::Capability::Capability_Name: Capability_Name

/// The cfg name of a compiled capability feature.
pub fn Fn(Feature: &str) -> String { format!("land_cap_{Feature}") }
