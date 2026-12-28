//! # Eliminate::Test::Integration::MtimeChain::MtimeChainIntoStructField: Assert a `let` bound to a method chain used in a struct literal is
//!
//! unchanged.

#[test]
fn MtimeChainIntoStructField() {

	crate::Support::TransformSupport::AssertUnchanged::Fn(
		r#"fn stat(data: &[u64]) -> Report {
            let MTime = data
                .iter()
                .copied()
                .filter(|x| *x > 0)
                .max()
                .unwrap_or(0);
            Report {
                count: data.len() as u64,
                mtime: MTime,
            }
        }"#,
	);
}
