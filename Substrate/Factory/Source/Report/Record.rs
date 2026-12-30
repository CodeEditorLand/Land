//! # Factory::Report::Record: one expansion record
//!
//! ## Contract
//!
//! - `Struct`: one expansion record carrying the word, shape name, stable shape
//!   ID, call-site path, origin and input/output digests.
//! - `New::Fn`, `Check::Fn`, `Parse::Fn`, `Text::Fn`: the record methods.
//!
//! ## Limits
//!
//! - A plain data shape; `Manifest` joins records on the same words and IDs.

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;

/// One expansion record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The record word (`expanded`, `error`, `shape`, ...).
	pub Word:Evidential::Record::Word::Enum::Enum,

	/// The shape or atom name.
	pub Shape:String,

	/// The stable declaration-order shape ID (0 for an atom).
	pub ID:u16,

	/// The authored call-site path and position.
	pub Here:String,

	/// The emitted location, when one exists.
	pub There:String,

	/// The provider/origin that supplied a bound value, when one exists.
	pub Origin:String,

	/// Digest of the expansion input.
	pub Input:String,

	/// Digest of the expansion output.
	pub Output:String,
}
