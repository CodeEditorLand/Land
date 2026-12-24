//! # Graph::Macro::Flow::Logged: Logged

#[macro_export]
macro_rules! Logged {

	(
		$Log:ident,

		$Channel:literal,

		$Format:literal $(, $Arg:expr)* $(,)?
	) => {
		$Log!($Channel, $Format $(, $Arg)*)
	};
}
