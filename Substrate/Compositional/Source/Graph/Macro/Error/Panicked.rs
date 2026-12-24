//! # Graph::Macro::Error::Panicked: Panicked

#[macro_export]
macro_rules! Panicked {

	($Format:literal $(, $Arg:expr)* $(,)?) => {
		panic!($Format $(, $Arg)*)
	};
}
