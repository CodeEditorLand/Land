//! # Eliminate::Contract::Options::New: the rules an inlining pass starts from
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: the default rules row (`MaxSize =
//!   Fallback::Size::Const`, `InlineComments = false`).
//! - `Of(MaxSize) -> Struct`: the default rules row with an explicit ceiling.
//! - `With_Inline_Comments() -> Struct`: the default rules row with
//!   `InlineComments = true`.
//!
//! ## Limits
//!
//! - Row construction only; every row carries the `Eliminate::Contract` origin.

/// The default rules an inlining pass starts from.
pub fn Fn() -> super::ContractOptionsRow { Of(Size::Const) }

/// The rules row with an explicit initialiser ceiling.
pub fn Of(MaxSize: usize) -> super::ContractOptionsRow {
	Row(super::Body { InlineComments: false, MaxSize })
}

/// The rules row with leading comments and attributes opted in.
pub fn With_Inline_Comments() -> super::ContractOptionsRow {
	Row(super::Body { InlineComments: true, MaxSize: Size::Const })
}

fn Row(Body: super::Body) -> super::ContractOptionsRow {
	let ID = format!("options/{}/{}", Body.MaxSize, Body.InlineComments);

	let mut Row = super::OptionsKind::Row_Of(ID, Body);

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Eliminate::Contract"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

use crate::Fallback::Size;
