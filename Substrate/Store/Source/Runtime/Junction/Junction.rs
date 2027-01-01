//! # LibraryStore::Runtime::Junction::Junction: one resolved junction

/// One resolved junction: the consumer's need, the producer's record, and the
/// state the bytes put it in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JunctionJunction {
	pub From: String,

	pub Kind: String,

	pub Variant: String,

	pub At: Option<String>,

	pub Digest: Option<String>,

	pub State: State::JunctionStateEnum,

	pub Why: Option<String>,
}

pub mod Label;

pub mod Sentence;

use super::*;
