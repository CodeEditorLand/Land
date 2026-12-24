//! # Graph::Macro::Contract::Names: Names

#[macro_export]
macro_rules! Names {

	(
		Enum: $Enum:ident,

		Get: $Get:ident,

		Rows: { $($V:ident => $s:literal),* $(,)? } $(,)?
	) => {
		impl $Enum {
			/// The variant's declared literal.
			pub fn $Get(&self) -> &'static str {
				match self {
					$(Self::$V { .. } => $s,)*
				}
			}
		}
	};
}
