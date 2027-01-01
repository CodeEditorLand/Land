//! # Spatial::Cell::Address::Parse_Key: parse a canonical cell key
//!
//! ## Contract
//!
//! - `Fn(<Cell>) -> Result<u64, String>` MUST parse a canonical 16-hex cell key
//!   back to the 64-bit id and refuse anything else.
//!
//! ## Limits
//!
//! - Exactly 16 lowercase hex digits; no prefix, no uppercase.

/// Parse a canonical 16-hex cell key back to the 64-bit id.
pub fn Fn(Cell:&str) -> Result<u64, String> {

	if Cell.len() != 16
		|| !Cell.chars().all(|Each| matches!(Each, '0'..='9' | 'a'..='f'))

	{
		return Err(format!(
			"S2 cell key `{Cell}` is not 16 lowercase hex digits"
		));
	}

	u64::from_str_radix(Cell, 16)
		.map_err(|Why| format!("S2 cell key `{Cell}` does not parse: {Why}"))
}
