//! # Graph::Macro::Error::Internal: Internal

#[macro_export]
macro_rules! Internal {

	($Status:ident, $Format:literal $(, $Arg:expr)* $(,)?) => {
		Err($Status::internal(format!($Format $(, $Arg)*)))
	};
}
