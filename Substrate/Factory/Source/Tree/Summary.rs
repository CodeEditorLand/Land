//! # Factory::Tree::Summary: what one expansion pass did
//!
//! ## Contract
//!
//! - `TreeSummaryRow`: authored file count, changed output count and the
//!   compile-time expansion manifest for one pass.
//!
//! ## Limits
//!
//! - A plain data shape; `OutWith::Fn` fills it.

/// What one expansion pass did.
#[derive(Debug, Default)]
pub struct TreeSummaryRow {
	/// Authored files read (Rust and assets).
	pub Authored: usize,

	/// Output files written or changed.
	pub Changed: usize,

	/// Compile-time expansion records for this pass.
	pub Manifest: crate::Report::Manifest::ReportManifest,
}
