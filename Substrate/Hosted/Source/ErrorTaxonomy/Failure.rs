//! # Hosted::ErrorTaxonomy::Failure: typed error-taxonomy failure row
//!
//! ## Contract
//!
//! - `Struct` always carries a stable `Code`, `Category`, `Severity` and a
//!   rendered `Message`; `Raw` preserves the original free text and `Raw_Code`
//!   the original unknown code when one existed.
//! - `From_Code` and `From_Text` are its constructors; `Into_Container` wraps
//!   it in its canonical Carrier row; `Kind`, `Container` and `Notice` are its
//!   Carrier row identity.
//!
//! ## Limits
//!
//! - A pure value row; I/O, clocks and wire encoding belong to callers.

/// Typed boundary failure: always carries a stable code, category, severity and
/// a rendered message; `Raw` preserves the original free text when one existed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Stable code from `Entry::Table::Const` (or `common.internal.unknown`).
	pub Code: &'static str,

	/// Coarse error family of `Code`.
	pub Category: Category,

	/// Severity of `Code`.
	pub Severity: Severity,

	/// Message rendered from the entry template or preserved from raw text.
	pub Message: String,

	/// Original text when this failure came from free text or an unknown code.
	pub Raw: Option<String>,

	/// Original unknown code when `Code` is the catch-all and a code was
	/// given.
	pub Raw_Code: Option<String>,
}

pub mod Container;

pub mod From_Code;

pub mod From_Text;

pub mod Into_Container;

pub mod Kind;

pub mod Notice;

use super::Vocabulary::Category::Enum as Category;
use super::Vocabulary::Severity::Enum as Severity;
