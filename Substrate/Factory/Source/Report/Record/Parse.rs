//! # Factory::Report::Record::Parse: parse one record line
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<Struct>`: parses one canonical row from its
//!   tab-separated line.
//!
//! ## Limits
//!
//! - Requires exactly eight fields and a valid word and identity.

/// Parse one record from its tab-separated line.
pub fn Fn(Text: &str) -> Option<super::Struct> {
	let Parts: Vec<&str> = Text.split('\t').collect();

	if Parts.len() != 8 {
		return None;
	}

	let Word = Evidential::Record::Word::Enum::RecordWord::Parse(Parts[0])?;

	let ID = Parts[2].parse::<u16>().ok()?;

	let Out = super::New::Fn(
		Word, Parts[1], ID, Parts[3], Parts[4], Parts[5], Parts[6], Parts[7],
	);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
