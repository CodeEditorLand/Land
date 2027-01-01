//! # Factory::Report::Manifest: the compile-time expansion manifest
//!
//! ## Contract
//!
//! - `ReportManifest`: every record emitted by one build, in emission order.
//! - `New::Fn`, `Push::Fn`, `Text::Fn`, `Len::Fn`, `Is_Empty::Fn`,
//!   `Digest::Fn`, `Parse::Fn`, `Write::Fn`, `Read::Fn`, `Check::Fn`: the
//!   manifest methods.
//!
//! ## Limits
//!
//! - A plain record list; rendering and file I/O are the child methods.

pub mod Check;

pub mod Digest;

pub mod IsEmpty;

pub mod Len;

pub mod New;

pub mod Parse;

pub mod Push;

pub mod Read;

pub mod Text;

pub mod Write;

/// The compile-time expansion manifest: every record emitted by one build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportManifest {
	/// Records in emission order.
	pub Entries: Vec<super::Record::Struct>,
}
