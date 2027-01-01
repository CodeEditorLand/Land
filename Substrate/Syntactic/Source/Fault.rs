//! # Syntactic::Fault: Fault

pub mod ImplDisplay;

/// What stopped a file from being read as a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyntacticFaultEnum {

	Missing(String),

	Read(String),

	Unknown(String),

	Parse(String),
}

use std::{fmt, path::Path};
