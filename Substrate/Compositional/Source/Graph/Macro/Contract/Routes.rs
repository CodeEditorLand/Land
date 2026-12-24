//! # Graph::Macro::Contract::Routes: Routes

#[macro_export]
macro_rules! Routes {

	($($t:tt)*) => {
		$crate::Trigger!($($t)*)
	};
}
