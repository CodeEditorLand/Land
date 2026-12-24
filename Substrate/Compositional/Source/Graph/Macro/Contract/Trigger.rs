//! # Graph::Macro::Contract::Trigger: Trigger

#[macro_export]
macro_rules! Trigger {

	(
		Match: $Key:expr,

		Log: $Log:ident,

		Channel: $Channel:literal,

		Rows: {
			$( $(#[$Attr:meta])* $Pat:pat $(if $Guard:expr)? => $Rhs:expr ),* $(,)?
		},

		Fallback: $Fallback:expr $(,)?
	) => {{
		let Key = $Key;

		match Key {
			$($(#[$Attr])* $Pat $(if $Guard)? => { $Log!($Channel, "{}", Key); $Rhs },)*
			_ => $Fallback,
		}
	}};

	(
		Match: $Key:expr,

		Rows: {
			$( $(#[$Attr:meta])* $Pat:pat $(if $Guard:expr)? => $Rhs:expr ),* $(,)?
		},

		Fallback: $Fallback:expr $(,)?
	) => {
		match $Key {
			$($(#[$Attr])* $Pat $(if $Guard)? => $Rhs,)*
			_ => $Fallback,
		}
	};
}
