//! # Eliminate::Test::Integration::MultiUseKept::RangeDoubleBoundKept: Assert a value read in both range bounds is unchanged and compiles.

#[test]
fn Fn() {

	// StartPort is read in both bounds of `StartPort..StartPort + 100`.
	crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn(
		r#"fn f() -> u16 {
            let StartPort = 9000u16;
            for Port in StartPort..StartPort + 100 {
                if Port > 9050 { return Port; }
            }
            0
        }"#,
		"",

		"MultiUseKept__RangeDoubleBoundKept",
	);
}
