//! # Graph::Macro::Contract::Lookup: Lookup

#[macro_export]
macro_rules! Lookup {

	($($t:tt)*) => {
		$crate::Trigger!($($t)*)
	};
}
