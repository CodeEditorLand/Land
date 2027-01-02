//! # Hosted::ExtensionCompatibility::Engine::Parse::Parse_Product_Date: parse one product build date

pub(in crate::ExtensionCompatibility::Engine) fn Fn(
	Text: &str,
) -> Option<(u16, u8, u8, u8, u8)> {
	let Digits: String =
		Text.chars().filter(|Character| Character.is_ascii_digit()).collect();

	if Digits.len() < 8 {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;

	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;

	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;

	let Hour =
		Digits.get(8..10).and_then(|Part| Part.parse::<u8>().ok()).unwrap_or(0);

	Some((
		Year,
		Month,
		Day,
		Hour,
		Digits
			.get(10..12)
			.and_then(|Part| Part.parse::<u8>().ok())
			.unwrap_or(0),
	))
}
