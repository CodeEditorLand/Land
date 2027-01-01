//! # Graph::Macro::Error::Fatal: Fatal

#[macro_export]
macro_rules! Fatal {

	($Format:literal, $Code:expr $(,)?) => {{
		eprintln!($Format);

		std::process::exit($Code);
	}};
}
