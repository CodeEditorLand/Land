//! # Graph::Macro::Error::Refused: Refused

#[macro_export]
macro_rules! Refused {

	($Format:literal $(, $Arg:expr)* $(,)?) => {{
		return Err(format!($Format $(, $Arg)*));
	}};
}
