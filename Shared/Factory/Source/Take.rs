//! # Take: require exactly N arguments
//!
//! ## What this is
//!
//! The arity check every generated shape emitter calls: it returns the
//! argument slice when the count matches, or a refusal naming the shape, the
//! expected count and the count it received.
//!
//! ## Why it exists
//!
//! The generated emitter binds `let [Param, ...] = Take(Call, N)?`. One
//! function owns the refusal message so every shape reports its arity the
//! same way.
//!
//! ## What it refuses
//!
//! A call whose argument count differs from the shape's declared parameter
//! count.

use syn::Expr;

use crate::Invocation::Call;

/// Require exactly `N` arguments and return them.
pub(crate) fn Fn<'a>(Call:&'a Call, N:usize) -> Result<&'a [Expr], String> {
	if Call.Argument.len() != N {
		return Err(format!(
			"shape `{}` expects {N} arguments, got {}",
			Call.Name,
			Call.Argument.len()
		));
	}

	Ok(&Call.Argument)
}
