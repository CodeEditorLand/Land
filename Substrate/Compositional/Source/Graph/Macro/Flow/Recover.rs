//! # Graph::Macro::Flow::Recover: Recover

#[macro_export]
macro_rules! Recover {

	(Result: $Expr:expr,Miss: | $Why:ident | $Miss:expr $(,)?) => {
		match $Expr {
			Ok(Each) => Each,

			Err($Why) => $Miss,
		}
	};

	(Result: $Expr:expr,Miss: $Miss:expr $(,)?) => {
		match $Expr {
			Ok(Each) => Each,

			Err(_) => $Miss,
		}
	};

	(Option: $Expr:expr,Miss: $Miss:expr $(,)?) => {
		match $Expr {
			Some(Each) => Each,

			None => $Miss,
		}
	};
}
