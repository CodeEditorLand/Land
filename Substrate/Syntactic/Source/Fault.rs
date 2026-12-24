//! # Syntactic::Fault: Fault

use std::{fmt, path::Path};

pub mod ImplDisplay;

/// What stopped a file from being read as a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	Missing(String),

	Read(String),

	Unknown(String),

	Parse(String),
}
