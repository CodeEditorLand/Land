//! # Eliminate::Transform::Test: what the rewriter must produce
//!
//! ## Contract
//!
//! - `Test harness:` the cases pin the rewriter's whole-text output:
//!   `Transform::Run::Fn` over each input compared with `prettyplease`'s
//!   rendering of the expected source.
//! - `MUST` keep every test name as discovery identity (mechanism: `#[test]`
//!   names).
//! - `MUST` compare the whole rendered text, not a fragment (mechanism:
//!   `AssertEliminates`, `AssertUnchanged`).
//!
//! ## Limits
//!
//! - Exercises the reformatting path (`Transform::Run`) only; the
//!   byte-preserving path has its own cases in `Preserve`.
//! - Does not compile the transformed source; only parses and renders it.

use crate::Options;

/// Run the reformatting inliner and render the result, or the unchanged
/// input when nothing moved.
fn Transform(Source:&str) -> String {

	crate::Transform::Run::Fn(Source, &Options::Struct::Default())
		.expect("transform failed")
		.unwrap_or_else(|| {
			let AST:syn::File = syn::parse_str(Source).unwrap();

			prettyplease::unparse(&AST)
		})
}

/// Render one source through `prettyplease` so expectations compare like
/// with like.
fn Normalise(Source:&str) -> String {

	let AST:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&AST)
}

/// Assert the inliner rewrites `Input` to the rendering of `Expected`.
fn AssertEliminates(Input:&str, Expected:&str) {

	assert_eq!(Transform(Input), Normalise(Expected));
}

/// Assert the inliner reports no change for `Input`.
fn AssertUnchanged(Input:&str) {

	let ResolvedOptions = Options::Struct::Default();

	let Result =
		crate::Transform::Run::Fn(Input, &ResolvedOptions).expect("transform");

	assert!(
		Result.is_none(),

		"expected no change but got:\n{}",

		Result.unwrap()
	);
}

/// A single-use literal binding is replaced at its read.
#[test]
fn SimpleInline() {

	AssertEliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
}

/// A chain of bindings collapses to the final value in one run.
#[test]
fn ChainInline() {

	AssertEliminates(
		"fn f() { let A = 1; let B = A; g(B); }",

		"fn f() { g(1); }",
	);
}

/// A binary initialiser in an operand position is parenthesised.
#[test]
fn BinaryExprParens() {

	AssertEliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",

		"fn f() { let _ = Y * (A + B); }",
	);
}

/// A binary initialiser as a call argument needs no parentheses.
#[test]
fn BinaryExprNoParensInFnArg() {

	AssertEliminates(
		"fn f() { let X = A + B; foo(X); }",

		"fn f() { foo(A + B); }",
	);
}

/// A `?` expression is inlined without a wrap.
#[test]
fn QuestionMarkInlined() {

	AssertEliminates(
		"async fn f() -> Result<(), E> { let X = foo().map_err(|e| e)?; \
		 bar(X); Ok(()) }",
		"async fn f() -> Result<(), E> { bar(foo().map_err(|e| e)?); Ok(()) }",
	);
}

/// An identifier token inside a `json!` stream is replaced by the call.
#[test]
fn InlineIntoJSONMacro() {

	AssertEliminates(
		r#"fn f() {
			let DataString = compute_data();
			emit(json!({ "data": DataString }));
		}"#,
		r#"fn f() {
			emit(json!({ "data": compute_data() }));
		}"#,
	);
}

/// A binding read in a macro and in an expression is kept.
#[test]
fn MacroAndExprMultiUseKept() {

	AssertUnchanged(
		r#"fn f() {
			let URI = compute_uri();
			dev_log!("{}", URI);
			let _ = URL::parse(URI);
		}"#,
	);
}

/// A binding read twice inside one macro is kept.
#[test]
fn MacroDoubleUseKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = val();
			emit(json!({ "a": X, "b": X }));
		}"#,
	);
}

/// A binding read only inside a `for` body must not be inlined: moving the
/// initialiser into the loop would run it once per iteration.
#[test]
fn LoopBodyBindingKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			for item in &collection { process(item, X); }
		}"#,
	);
}

/// A binding read only inside a `while` body is kept.
#[test]
fn WhileBodyBindingKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			while cond { process(X); }
		}"#,
	);
}

/// A binding read only inside a `loop` body is kept.
#[test]
fn LoopExprBindingKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = expensive();
			loop { process(X); break; }
		}"#,
	);
}

/// A literal binding read outside any loop is still inlined.
#[test]
fn OutsideLoopStillInlined() {

	AssertEliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
}

/// The clone helper must stay when the original is moved into a request
/// struct between the declaration and the log line.
#[test]
fn DisplayCloneKeptWhenOriginalMovedFirst() {

	AssertUnchanged(
		r#"
			pub async fn get_file_info(
				request_id: String,

				path: String,
			) -> Result<(), E> {
				let path_display = path.clone();

				client
					.get_file_info(Request::new(FileInfoRequest {
						request_id,
						path,
					}))
					.await?;

				devlog!("{}", path_display, path.clone());

				Ok(())
			}
		"#,
	);
}

/// The same move-safety rule keeps a clone helper for a second field.
#[test]
fn SectionDisplayCloneKeptWhenOriginalMovedFirst() {

	AssertUnchanged(
		r#"
			pub async fn get_configuration(
				request_id: String,

				section: String,
			) -> Result<(), E> {
				let section_display = section.clone();

				client
					.get_configuration(Request::new(ConfigurationRequest {
						request_id,
						section,
					}))
					.await?;

				devlog!("{}", section_display, section.clone());

				Ok(())
			}
		"#,
	);
}

/// A clone call is impure and kept even when the original is not moved.
#[test]
fn DisplayCloneInlinedWhenOriginalNotMoved() {

	AssertUnchanged(
		r#"
			pub async fn log_path(path: String) -> Result<(), E> {
				let path_display = path.clone();

				devlog!("{}", path_display);

				Ok(())
			}
		"#,
	);
}

/// Two chained bindings around `?` inline into the call argument.
#[test]
fn URLPatternInlined() {

	AssertEliminates(
		r#"
		pub async fn Fn(
			Service: &CocoonServiceImpl,

			Request: ProvideCodeLensesRequest,
		) -> Result<Response<ProvideCodeLensesResponse>, Status> {
			let URI = Request.uri.as_ref().map(|U| U.value.as_str())
				.unwrap_or("");

			let DocumentURI = URL::parse(URI)
				.map_err(|E| Status::invalid_argument(
					format!("Invalid URI: {}", E)
				))?;

			match Service.environment.ProvideCodeLenses(DocumentURI).await {
				Ok(_) => Ok(Response::new(
					ProvideCodeLensesResponse::default(),
				)),

				Err(Error) => Err(Status::internal(format!(
					"Code lenses failed: {}",

					Error
				))),
			}
		}

	"#,
		r#"
		pub async fn Fn(
			Service: &CocoonServiceImpl,

			Request: ProvideCodeLensesRequest,
		) -> Result<Response<ProvideCodeLensesResponse>, Status> {
			match Service
				.environment
				.ProvideCodeLenses(
					URL::parse(Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""))
						.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
				)
				.await
			{
				Ok(_) => Ok(Response::new(ProvideCodeLensesResponse::default())),

				Err(Error) => Err(Status::internal(format!("Code lenses failed: {}", Error))),
			}
		}

	"#,
	);
}

/// A binding read by two statements is kept.
#[test]
fn MultiUseKept() {

	AssertUnchanged("fn f() { let X = foo(); bar(X); baz(X); }");
}

/// A `mut` binding is kept even when it is read once.
#[test]
fn MutKept() { AssertUnchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }

/// The closure value itself is single-use and inlines; the binding it
/// captures (`X = heavy()`) is not moved into the closure body.
#[test]
fn ClosureCaptureKept() {

	AssertEliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",

		"fn f() { let X = heavy(); call(move || X); }",
	);
}

/// A second run over already-inlined output reports no change.
#[test]
fn Idempotent() {

	let ResolvedOptions = Options::Struct::Default();

	let First = crate::Transform::Run::Fn(
		r#"fn f() { let X = 5; g(X); }"#,

		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should change");

	assert!(
		crate::Transform::Run::Fn(&First, &ResolvedOptions).unwrap().is_none(),

		"second pass must be a no-op:\n{}",

		First
	);
}

/// A field read crosses an effectful statement that does not touch its base.
#[test]
fn FieldCrossesEffectfulStatement() {

	AssertEliminates(
		"fn f() { let X = A.b; log(); g(X); }",

		"fn f() { log(); g(A.b); }",
	);
}

/// A field read crosses an intervening pure method call on its base.
#[test]
fn FieldCrossesPureMethodStatement() {

	AssertEliminates(
		"fn f() { let X = A.b; let n = A.len(); g(X); }",

		"fn f() { let n = A.len(); g(A.b); }",
	);
}

/// A field read does not cross a write to its base.
#[test]
fn FieldKeptWhenBaseMutated() {

	AssertUnchanged("fn f() { let X = A.b; A.b = 2; g(X); }");
}

/// A clone does not cross a move of its base into a call argument, even when
/// the call is the receiver of another method call.
#[test]
fn CloneKeptWhenBaseMovedThroughReceiver() {

	AssertUnchanged(
		"fn f() { let X = A.b.clone(); B.send(A).unwrap(); dev_log!(\"{}\", X); }",
	);
}

/// A clone does not cross a mutating method call on its base.
#[test]
fn CloneKeptWhenBaseMutated() {

	AssertUnchanged("fn f() { let X = A.clone(); A.push(1); g(X); }");
}

/// A clone crosses a borrow-only method call on its base.
#[test]
fn CloneCrossesBorrowMethodOnBase() {

	AssertEliminates(
		"fn f() { let X = A.clone(); let n = A.len(); g(X, n); }",

		"fn f() { let n = A.len(); g(A.clone(), n); }",
	);
}

/// A clone crosses an effectful statement that does not touch its base.
#[test]
fn CloneCrossesEffectfulStatement() {

	AssertEliminates(
		"fn f() { let X = A.clone(); log(); g(X); }",

		"fn f() { log(); g(A.clone()); }",
	);
}

/// A clone does not cross a consuming method call on its base.
#[test]
fn CloneKeptWhenBaseConsumed() {

	AssertUnchanged("fn f() { let X = A.clone(); let _ = A.unwrap(); g(X); }");
}

/// A clone does not cross a shadow of its base.
#[test]
fn CloneKeptWhenShadowed() {

	AssertUnchanged(
		"fn f() { let X = A.clone(); let A = other; take(A); take2(A); g(X); }",
	);
}

/// A literal container of field reads crosses an unrelated statement.
#[test]
fn ContainerCrossesEffectfulStatement() {

	AssertEliminates(
		"fn f() { let X = [A.b, C.d]; log(); g(X); }",

		"fn f() { log(); g([A.b, C.d]); }",
	);
}

/// A block-level `const` used once is inlined into its read.
#[test]
fn BlockConstInlined() {

	AssertEliminates(
		"fn f() { const N: usize = 5; g(N); }",

		"fn f() { g({ let Eliminated: usize = 5; Eliminated }); }",
	);
}

/// A private top-level `const` used once is inlined into its read.
#[test]
fn TopConstInlined() {

	AssertEliminates(
		"const N: usize = 5;\n\nfn f() { g(N); }",

		"fn f() { g({ let Eliminated: usize = 5; Eliminated }); }",
	);
}

/// A field read whose base is used later is not moved into a loop: the loop
/// may mutate its base.
#[test]
fn LoopFieldReadKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = A.b;
			for item in &collection { process(item, X); }
			take(A);
		}"#,
	);
}

/// A field read whose base is never used after the declaration may move into
/// a loop.
#[test]
fn LoopFieldUnusedBaseInlined() {

	AssertEliminates(
		"fn f() { let X = A.b; for item in &collection { process(item, X); } }",

		"fn f() { for item in &collection { process(item, A.b); } }",
	);
}

/// A clone whose base is never used after the declaration may move into a
/// closure.
#[test]
fn ClosureCloneUnusedBaseInlined() {

	AssertEliminates(
		"fn f() { let X = A.clone(); call(|| g(X)); }",

		"fn f() { call(|| g(A.clone())); }",
	);
}

/// A literal read inside a loop is still inlined.
#[test]
fn LoopLiteralInlined() {

	AssertEliminates(
		"fn f() { let X = 5; for item in &collection { process(item, X); } }",

		"fn f() { for item in &collection { process(item, 5); } }",
	);
}
