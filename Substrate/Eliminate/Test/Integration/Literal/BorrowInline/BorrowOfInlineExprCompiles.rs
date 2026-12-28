//! # Eliminate::Test::Integration::BorrowInline::BorrowOfInlineExprCompiles: Assert a method-call initialiser is inlined into the borrow that uses it.

#[test]
fn BorrowOfInlineExprCompiles() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"
            use std::path::PathBuf;
            pub fn Fn(Base: &PathBuf) -> std::io::Result<()> {
                let Directory = Base.join("window1");

                std::fs::create_dir_all(&Directory)?;

                Ok(())
            }
        "#,
		r#"
            use std::path::PathBuf;
            pub fn Fn(Base: &PathBuf) -> std::io::Result<()> {
                std::fs::create_dir_all(&Base.join("window1"))?;

                Ok(())
            }
        "#,
	);
}
