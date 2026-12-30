//! # Eliminate::Test::Integration::MtimeChain::MultiUseDataKept: Assert a struct literal with three iterator chains is unchanged and
//!
//! compiles.

#[test]
fn MultiUseDataKept() {

	crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn(
		r#"fn stat2(data: &[u64]) -> Report2 {
            Report2 {
                count: data.len() as u64,
                max:   data.iter().copied().max().unwrap_or(0),
                sum:   data.iter().copied().sum(),
            }
        }"#,
		"struct Report2 { count: u64, max: u64, sum: u64 }",

		"MtimeChain__MultiUseDataKept",
	);
}
