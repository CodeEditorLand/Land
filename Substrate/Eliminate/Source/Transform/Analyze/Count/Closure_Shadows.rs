//! # Eliminate::Transform::Analyze::Count::Closure_Shadows: whether a closure shadows

/// Whether a closure parameter binds `Target`: a plain, typed, `mut`, `ref`
/// or destructured parameter pattern.
pub fn Fn(Closure: &syn::ExprClosure, Target: &str) -> bool {
	Closure.inputs.iter().any(|Input| super::Pat_Binds::Fn(Input, Target))
}
