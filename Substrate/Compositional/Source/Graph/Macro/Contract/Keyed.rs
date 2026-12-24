//! # Graph::Macro::Contract::Keyed: Keyed

#[macro_export]
macro_rules! Keyed {

	(
		Enum: $Enum:ident,

		Get: $Get:ident,

		Param: $Param:ident,

		Payload: $Payload:ident,

		Rows: { $($Rows:tt)* } $(,)?
	) => {
		$crate::Keyed!(@Payload $Enum $Get $Param $Payload [] []; $($Rows)*);
	};

	(
		Enum: $Enum:ident,

		Get: $Get:ident,

		Param: $Param:ident,

		Rows: { $($Rows:tt)* } $(,)?
	) => {
		$crate::Keyed!(@Unit $Enum $Get $Param [] []; $($Rows)*);
	};

	// Payload row: `Variant(Ctor tokens) => "literal",`
	(
		@Payload $Enum:ident $Get:ident $Param:ident $Payload:ident
		[$($G:tt)*] [$($P:tt)*];
		$V:ident ( $($Ctor:tt)* ) => $s:literal, $($rest:tt)*
	) => {
		$crate::Keyed!(@Payload $Enum $Get $Param $Payload
			[$($G)* Self::$V(..) => $s,]
			[$($P)* $s => Some(Self::$V($($Ctor)*)),];
			$($rest)*);
	};

	// Payload row without a payload: `Variant => "literal",`
	(
		@Payload $Enum:ident $Get:ident $Param:ident $Payload:ident
		[$($G:tt)*] [$($P:tt)*];
		$V:ident => $s:literal, $($rest:tt)*
	) => {
		$crate::Keyed!(@Payload $Enum $Get $Param $Payload
			[$($G)* Self::$V => $s,]
			[$($P)* $s => Some(Self::$V),];
			$($rest)*);
	};

	// Payload table complete: the getter and `From_Kind`.
	(
		@Payload $Enum:ident $Get:ident $Param:ident $Payload:ident
		[$($G:tt)*] [$($P:tt)*];
	) => {
		impl $Enum {
			/// The variant's declared literal.
			pub fn $Get(&self) -> &'static str {
				match self {
					$($G)*
				}
			}

			/// Build the variant from its kind literal and payload.
			pub fn From_Kind($Param:&str, $Payload:&str) -> Option<Self> {
				match $Param {
					$($P)*
					_ => None,
				}
			}
		}
	};

	// Unit row: `Variant => "literal",`
	(
		@Unit $Enum:ident $Get:ident $Param:ident [$($G:tt)*] [$($P:tt)*];
		$V:ident => $s:literal, $($rest:tt)*
	) => {
		$crate::Keyed!(@Unit $Enum $Get $Param
			[$($G)* Self::$V => $s,]
			[$($P)* $s => Some(Self::$V),];
			$($rest)*);
	};

	// Unit table complete: the getter and `Parse`.
	(
		@Unit $Enum:ident $Get:ident $Param:ident [$($G:tt)*] [$($P:tt)*];
	) => {
		impl $Enum {
			/// The variant's declared literal.
			pub fn $Get(&self) -> &'static str {
				match self {
					$($G)*
				}
			}

			/// Parse the variant from its declared literal.
			pub fn Parse($Param:&str) -> Option<Self> {
				match $Param {
					$($P)*
					_ => None,
				}
			}
		}
	};
}
