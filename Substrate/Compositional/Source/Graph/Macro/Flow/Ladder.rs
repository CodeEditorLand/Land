//! # Graph::Macro::Flow::Ladder: Ladder

#[macro_export]
macro_rules! Ladder {

	(
		Miss: $Miss:expr,

		Steps: { $( $Var:ident = $Kind:ident: $Expr:expr ),* $(,)? },

		Then: $Then:block $(,)?
	) => {{
		$( let $Var = $crate::Recover!($Kind: $Expr, Miss: $Miss); )*
		$Then
	}};
}
