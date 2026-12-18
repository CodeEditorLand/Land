//! # Compositional::Regime: typed regime tokens from the declared axes
//!
//! ## Contract
//!
//! - One `Regime!` invocation MUST generate one module per axis (`Product`,
//!   `TierSchemeAssets`, `TierIPC`, `Compiler`, `Profile`) with `ALL`,
//!   `Contains`, one `pub const` per token, plus `Axes()`, `Known` and `Check`.
//! - A token not `Axis=Value`, an axis/value outside the table, or a
//!   hand-written token list MUST be refused.
//!
//! ## Limits
//!
//! - Callers name `Regime::TierIPC::Node`, never a bare string.
//! - One typed declaration; no free-string regimes.

/// Declare the regime axes and their tokens: one module per axis, `Axes()`,
/// `Known` and `Check` in the invoking module.
#[macro_export]
macro_rules! Regime {

	(
		Axes: {
			$( $Axis:ident : [ $($Token:ident),* $(,)? ] ),* $(,)?
		} $(,)?
	) => {
		$(
			/// Declared tokens for this regime axis.
			pub mod $Axis {
				$(
					/// One declared token value.
					pub const $Token:&str = stringify!($Token);
				)*

				/// Every declared token value.
				pub const ALL:&[&str] = &[ $( $Token ),* ];

				/// Whether the value is declared on this axis.
				pub fn Contains(Value:&str) -> bool {
					ALL.contains(&Value)
				}
			}
		)*

		/// Every declared axis paired with its token values.
		pub fn Axes() -> Vec<(&'static str, &'static [&'static str])> {
			vec![ $( (stringify!($Axis), $Axis::ALL) ),* ]
		}

		/// Whether `Axis` is declared and `Token` is one of its values.
		pub fn Known(Axis:&str, Token:&str) -> bool {
			match Axis {
				$( stringify!($Axis) => $Axis::Contains(Token), )*

				_ => false,
			}
		}

		/// Check every `Axis=Value` token against the declared axes.
		pub fn Check(Tokens:&[String]) -> Result<(), String> {
			for Each in Tokens {
				let Some((Axis, Value)) = Each.split_once('=') else {
					return Err(format!(
						"regime token `{Each}` is not `Axis=Value`"
					));
				};

				if !Known(Axis, Value) {
					return Err(format!("regime token `{Each}` is not declared"));
				}
			}

			Ok(())
		}
	};
}

crate::Regime! {
	Axes: {
		Product: [Server, Static, IPC],

		TierSchemeAssets: [Embedded, FileSystem],

		TierIPC: [Mountain, Node, NodeDeferred],

		Compiler: [Rest, ESBuild],

		Profile: [Debug, Release],
	}
}
