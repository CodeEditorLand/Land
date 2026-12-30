//! # Eliminate::Test::Integration::MatchScrutinee::OptionBindingIntoMatchScrutinee: Assert a `let` bound to a method call used as a `match` scrutinee inlines.

#[test]
fn OptionBindingIntoMatchScrutinee() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(items: &[u64]) -> Result<u64, String> {
            let TermID = items.iter().copied().find(|x| *x > 0);
            match TermID {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
		r#"fn f(items: &[u64]) -> Result<u64, String> {
            match items.iter().copied().find(|x| *x > 0) {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
	);
}
