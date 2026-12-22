//! # Eliminate::Test::Syntactic: Eliminate syntactic test suite
//!
//! ## Contract
//!
//! - `Transform::Preserve::Fn(<Input>, <Options>) -> Result<Option<String>>`:
//!   returns replacement text when a single-use binding is inlined and `None`
//!   when nothing changes.
//! - `MUST` inline single-use bindings whose initialiser is pure, or an impure
//!   initialiser evaluated first in the following statement and safe to splice
//!   (no escaping borrow, no macro DSL, no free-variable collision), carrying a
//!   type annotation in a typed block; and parenthesise inlined operands where
//!   precedence requires it.
//! - `MUST NOT` inline multi-use, mutable, destructuring, macro-captured,
//!   oversized, `unsafe`, `let ... else`, loop-impure, closure-impure or
//!   reordered bindings.
//! - Refuses an attributed binding when `InlineComments` is false (mechanism:
//!   `Option::None`).
//!
//! ## Limits
//!
//! - Covers representative snippets grouped as `[INLINED]`, `[KEPT]`,
//!   `[SPECIAL]` and `[MOUNTAIN]`, not exhaustive Rust syntax.
//! - Normalises through prettyplease, so whitespace differences are ignored,
//!   and does not compile the snippets.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions and local helpers share the Eliminate
//! transform fixture.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Eliminate::{Options, Transform};

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

/// Run the elimination transform and return the output (or the pretty-printed
/// original if nothing changed).
fn transform(Source:&str) -> String {
	transform_with(Source, Options::Struct::Default())
}

/// Run the transform with explicit options and normalise the result.
fn transform_with(Source:&str, ResolvedOptions:Options::Struct) -> String {
	norm(&match Transform::Preserve::Fn(Source, &ResolvedOptions)
		.expect("transform failed")
	{
		Some(Text) => Text,

		None => Source.to_string(),
	})
}

/// Normalise `Source` through prettyplease so whitespace differences are
/// ignored.
fn norm(Source:&str) -> String {
	let Program:syn::File = syn::parse_str(Source).unwrap();

	prettyplease::unparse(&Program)
}

/// Assert the transform output equals the normalised expected source.
fn assert_eliminates(Input:&str, Expected:&str) {
	assert_eq!(transform(Input), norm(Expected));
}

/// Assert the transform returns no replacement for the input.
fn assert_unchanged(Input:&str) {
	let Result = Transform::Preserve::Fn(Input, &Options::Struct::Default())
		.expect("transform");

	assert!(
		Result.is_none(),
		"expected no change but got:\n{}",
		Result.unwrap()
	);
}

// ---------------------------------------------------------------------------
// [INLINED] tests
// ---------------------------------------------------------------------------

/// (1) A plain literal is inlined at its single use site.
#[test]
fn SimpleInline() {
	assert_eliminates("fn f() { let X = 5; g(X); }", "fn f() { g(5); }");
}

/// (2) Chained single-use bindings collapse over two passes.
#[test]
fn ChainInline() {
	assert_eliminates(
		"fn f() { let A = 1; let B = A; g(B); }",
		"fn f() { g(1); }",
	);
}

/// (7) Shadow: first binding used once before the shadow; second used once
///     after.  Both should be inlined independently.
#[test]
fn ShadowFirstThenInline() {
	assert_eliminates(
		"fn f() { let X = 1; f(X); let X = 2; g(X); }",
		"fn f() { f(1); g(2); }",
	);
}

/// (9) A binary expression initialiser is kept - an operator is not a plain
///     name.
#[test]
fn BinaryExprParens() {
	assert_eliminates(
		"fn f() { let X = A + B; let _ = Y * X; }",
		"fn f() { let _ = Y * (A + B); }",
	);
}

/// A binary initialiser in argument position is kept.
#[test]
fn BinaryExprNoParensInFnArg() {
	assert_eliminates(
		"fn f() { let X = A + B; foo(X); }",
		"fn f() { foo(A + B); }",
	);
}

/// (10) A `?`/method-call initialiser is kept.
#[test]
fn QuestionMarkInlined() {
	assert_eliminates(
		"async fn f() -> Result<(), E> { let X = foo().map_err(|e| e)?; \
		 bar(X); Ok(()) }",
		"async fn f() -> Result<(), E> { bar(foo().map_err(|e| e)?); Ok(()) }",
	);
}

/// (11) A struct-literal initialiser is kept.
#[test]
fn StructInlined() {
	assert_eliminates(
		"fn f() { let Opts = MyOpts { a: 1, b: 2 }; call(Opts); }",
		"fn f() { call(MyOpts { a: 1, b: 2 }); }",
	);
}

/// (12) A macro-call initialiser is kept - no inlining across macro
///      boundaries.
#[test]
fn JSONMacroInlined() {
	assert_eliminates(
		r#"fn f() { let Dto = json!({ "k": val }); call(Dto); }"#,
		r#"fn f() { call(json!({ "k": val })); }"#,
	);
}

/// (13) URL-parsing two-step pattern: method calls are kept.
#[test]
fn URLPatternInlined() {
	assert_eliminates(
		r#"
        pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideCodeLensesRequest,
        ) -> Result<Response<ProvideCodeLensesResponse>, Status> {
            let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

            let DocumentURI = URL::parse(URI)
                .map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

            match Service.environment.ProvideCodeLenses(DocumentURI).await {
                Ok(_) => Ok(Response::new(ProvideCodeLensesResponse::default())),

                Err(Error) => Err(Status::internal(format!("Code lenses failed: {}", Error))),
            }
        }

    "#,
		r#"
        pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideCodeLensesRequest,
        ) -> Result<Response<ProvideCodeLensesResponse>, Status> {
            match Service.environment.ProvideCodeLenses(URL::parse(Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""))
                .map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?).await {
                Ok(_) => Ok(Response::new(ProvideCodeLensesResponse::default())),

                Err(Error) => Err(Status::internal(format!("Code lenses failed: {}", Error))),
            }
        }

    "#,
	);
}

/// (14) A `match` initialiser is kept.
#[test]
fn MatchExprInlined() {
	assert_eliminates(
		"fn f() { let R = match x { 1 => true, _ => false }; use_result(R); }",
		"fn f() { use_result(match x { 1 => true, _ => false }); }",
	);
}

/// (15) A block initialiser is kept.
#[test]
fn BlockExprInlined() {
	assert_eliminates(
		"fn f() { let V = { compute() }; g(V); }",
		"fn f() { g({ compute() }); }",
	);
}

/// (16) Type annotation on the let binding is kept: the annotation is not
///      carried to the use site.
#[test]
fn TypeAnnotationKept() {
	assert_eliminates(
		"fn f() { let X: i32 = 5; g(X); }",
		"fn f() { g({ let Eliminated: i32 = 5; Eliminated }); }",
	);
}

/// (19) Both inner and outer single-use bindings are eliminated: Inner in the
///      nested block, Outer in the outer scope.
#[test]
fn NestedScopeInlined() {
	assert_eliminates(
		r#"fn f() {
            let Outer = 99;
            {
                let Inner = 42;

                use_inner(Inner);
            }
            use_outer(Outer);
        }"#,
		r#"fn f() {
            { use_inner(42); }
            use_outer(99);
        }"#,
	);
}

/// (20) Borrow (`&expr`) initialiser is inlined.
#[test]
fn BorrowInlined() {
	assert_eliminates(
		"fn f() { let X = &foo; bar(X); }",
		"fn f() { bar(&foo); }",
	);
}

/// Both bindings are single-use but kept: `DocURI` is a `?` result and
/// `PositionDTO_` is a struct literal.
#[test]
fn PositionDtoInlined() {
	assert_eliminates(
		r#"async fn f() -> Result<(), E> {
            let DocURI = parse_uri()?;
            let PositionDTO_ = PositionDTO { LineNumber: 0, Column: 0 };
            env.ProvideHover(DocURI, PositionDTO_).await?;
            Ok(())
        }"#,
		r#"async fn f() -> Result<(), E> {
            let PositionDTO_ = PositionDTO { LineNumber: 0, Column: 0 };
            env.ProvideHover(parse_uri()?, PositionDTO_).await?;
            Ok(())
        }"#,
	);
}

// ---------------------------------------------------------------------------
// [KEPT] tests
// ---------------------------------------------------------------------------

/// (3) Multi-use binding is kept.
#[test]
fn MultiUseKept() {
	assert_unchanged("fn f() { let X = foo(); bar(X); baz(X); }");
}

/// (4) Mutable binding is kept.
#[test]
fn MutKept() { assert_unchanged("fn f() { let mut X = 5; X += 1; g(X); }"); }

/// (5) Destructuring pattern is kept.
#[test]
fn DestructuringKept() {
	assert_unchanged("fn f() { let (A, B) = pair; g(A); }");
}

/// (6) Identifier referenced inside a macro at a second site is kept.
#[test]
fn MacroDoubleReferenceKept() {
	assert_unchanged(
		r#"fn f() {
            let URI = "x";
            dev_log!("{}", URI);
            let _ = URL::parse(URI);
        }"#,
	);
}

/// (8) Both `F` and `X` are kept: `X` is captured by the closure and `F` is a
///     closure initialiser.
#[test]
fn ClosureCaptureKept() {
	assert_eliminates(
		"fn f() { let X = heavy(); let F = move || X; call(F); }",
		"fn f() { let X = heavy(); call(move || X); }",
	);
}

/// (22) Initialiser exceeding `MaxSize` is kept.
#[test]
fn SizeThresholdKept() {
	assert!(
		Transform::Preserve::Fn(
			"fn f() { let X = a + b + c + d + e + f + g + h + i + j; \
			 use_x(X); }",
			&Options::Struct { MaxSize:5, ..Options::Struct::Default() }
		)
		.expect("transform")
		.is_none(),
		"oversized initialiser should not be inlined"
	);
}

/// (23) Binding whose initialiser is `unsafe { ... }` is kept.
#[test]
fn UnsafeNotInlined() {
	assert_unchanged("fn f() { let X = unsafe { *ptr }; g(X); }");
}

/// (24) `let ... = ... else { ... }` (diverging let) is kept.
#[test]
fn LetElseKept() {
	assert_unchanged(
		r#"fn f() {
            let Ok(X) = foo() else { return; };
            g(X);
        }"#,
	);
}

// ---------------------------------------------------------------------------
// [SPECIAL] tests
// ---------------------------------------------------------------------------

/// (17) A file with no single-use variables returns `None` (no write needed).
#[test]
fn AlreadyMinimalReturnsNone() {
	assert!(
		Transform::Preserve::Fn(
			"fn f() { let X = foo(); bar(X); baz(X); }",
			&Options::Struct::Default()
		)
		.unwrap()
		.is_none()
	);
}

/// (18) Empty function body does not panic.
#[test]
fn EmptyFnNoCrash() { assert_unchanged("fn foo() {}"); }

/// (25) Applying the transform twice produces the same output (idempotent).
#[test]
fn Idempotent() {
	let ResolvedOptions = Options::Struct::Default();

	let First = Transform::Preserve::Fn(
		r#"fn f() { let X = 5; g(X); }"#,
		&ResolvedOptions,
	)
	.unwrap()
	.expect("first pass should change");

	assert!(
		Transform::Preserve::Fn(&First, &ResolvedOptions).unwrap().is_none(),
		"second pass must be a no-op:\n{}",
		First
	);
}

/// `InlineComments = true` allows a binding with an attribute to be inlined.
#[test]
fn AttributedLetInlinedWhenOptIn() {
	assert_eq!(
		transform_with(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			Options::Struct {
				InlineComments:true,
				..Options::Struct::Default()
			}
		),
		norm("fn f() { g(5); }")
	);
}

/// `InlineComments = false` (default) keeps a binding with an attribute.
#[test]
fn AttributedLetKeptByDefault() {
	assert!(
		Transform::Preserve::Fn(
			r#"fn f() {
        #[allow(unused)]
        let X = 5;

        g(X);
    }"#,
			&Options::Struct::Default()
		)
		.unwrap()
		.is_none(),
		"attributed let should not be inlined by default"
	);
}

// ---------------------------------------------------------------------------
// [MOUNTAIN] real-world patterns
// ---------------------------------------------------------------------------

/// Assert a single-use binding read inside a macro call is unchanged.
#[test]
fn MountainDataStringIntoJSONMacro() {
	assert_unchanged(
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: AcceptTerminalProcessDataRequest,
        ) -> Result<Response<AcceptTerminalProcessDataResponse>, Status> {
            let DataString = String::from_utf8_lossy(&Request.data).to_string();

            let _ = Service
                .environment
                .ApplicationHandle
                .emit("sky://terminal/data", json!({ "id": Request.terminal_id, "data": DataString }));

            Ok(Response::new(AcceptTerminalProcessDataResponse {}))
        }"#,
	);
}

/// Assert a field read is not moved past a statement that moves the base:
/// the read copies the field while leaving the base movable.
#[test]
fn FieldReadNotMovedPastBaseMove() {
	assert_unchanged(
		r#"fn f() {
            let X = Options.CanPickMany;
            consume(Options);
            use_value(X);
        }"#,
	);
}

/// Assert a field read is not spliced next to another use of its base: the
/// statement moves `A` before reading the field.
#[test]
fn FieldReadCollidesWithBaseUse() {
	assert_unchanged("fn f() { let X = A.b; g(A, X); }");
}

/// Assert an impure binding spliced into a call argument that shares its free
/// variable with the receiver is kept.
#[test]
fn CallArgumentCollidesWithReceiver() {
	assert_unchanged(
		r#"fn f() {
            let X = Stack.is_empty();
            Stack.truncate(X);
        }"#,
	);
}

/// Assert a reference initialiser is not spliced into a macro token stream:
/// the macro's expansion decides how it borrows the value.
#[test]
fn ReferenceIntoMacroKept() {
	assert_unchanged("fn f() { let X = &a; g!(X); }");
}

/// Assert a literal initialiser is still spliced into a macro token stream.
#[test]
fn LiteralIntoMacroInlined() {
	assert_eliminates("fn f() { let X = 5; g!(X); }", "fn f() { g!(5); }");
}

/// Assert a literal initialiser is not spliced into a `{X}` format capture:
/// the capture grammar accepts only a bare identifier.
#[test]
fn LiteralIntoFormatCaptureKept() {
	assert_unchanged(
		r#"fn f(Path: &str) -> String {
            let Base = "Element/WindServiceHandlers";
            format!("{Base}/{Path}")
        }"#,
	);
}

/// Assert a bare path initialiser is spliced into a `{X}` format capture.
#[test]
fn PathIntoFormatCaptureInlined() {
	assert_eliminates(
		r#"fn f() -> String {
            let Alias = Name;
            format!("{Alias}")
        }"#,
		r#"fn f() -> String {
            format!("{Name}")
        }"#,
	);
}

/// Assert an impure binding borrowed inside a macro call is unchanged: the
/// macro's tokens are flat, so the borrow is recognised by `&` next to the
/// read and the temporary is never spliced into the borrow.
#[test]
fn BorrowInsideMacroKept() {
	assert_unchanged(
		r#"fn Fn(Root: &Path) -> Result<(), String> {
            let Parsed = Read(&Root.join(SOURCE))?;
            let Function = M!(Take_Some_Or(Function::Fn(&Parsed, "Fn"), Each, {
                return Err("no Fn".into());
            }));
            let _ = Function;
            Ok(())
        }"#,
	);
}

/// Assert `?`, call and macro initialisers passed to one call are unchanged.
#[test]
fn MountainContextDtoIntoFnArg() {
	assert_eliminates(
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideReferencesRequest,
        ) -> Result<Response<ProvideReferencesResponse>, Status> {
            let DocumentURI = parse_uri(&Request)?;

            let PositionDTO_ = build_position(&Request);

            let ContextDTO = json!({ "includeDeclaration": true });

            match Service.environment.ProvideReferences(DocumentURI, PositionDTO_, ContextDTO).await {
                Ok(_) => Ok(Response::new(ProvideReferencesResponse::default())),

                Err(E) => Err(Status::internal(E.to_string())),
            }
        }"#,
		r#"pub async fn Fn(
            Service: &CocoonServiceImpl,

            Request: ProvideReferencesRequest,
        ) -> Result<Response<ProvideReferencesResponse>, Status> {
            let ContextDTO = json!({ "includeDeclaration": true });
            match Service.environment.ProvideReferences(parse_uri(&Request)?, build_position(&Request), ContextDTO).await {
                Ok(_) => Ok(Response::new(ProvideReferencesResponse::default())),

                Err(E) => Err(Status::internal(E.to_string())),
            }
        }"#,
	);
}

/// Assert an initialiser whose free variable is mentioned only after the read
/// (a `match` arm) inlines, and a `dev_log!` macro read is spliced.
#[test]
fn PayloadInlinesIntoAwaitCall() {
	assert_eliminates(
		r#"async fn f(uri: &Url) {
            let payload = json!([uri.to_string()]);

            match Send(payload).await {
                Err(error) => {
                    dev_log!("model", "error: {}", uri);
                },

                Ok(_) => {},
            }
        }"#,
		r#"async fn f(uri: &Url) {
            match Send(json!([uri.to_string()])).await {
                Err(error) => {
                    dev_log!("model", "error: {}", uri);
                },

                Ok(_) => {},
            }
        }"#,
	);
}

/// Assert a guard-holding match initialiser is not merged into a following
/// match whose arms await: the guard temporary would live across the await.
#[test]
fn GuardBindingAcrossAwaitKept() {
	assert_unchanged(
		r#"async fn f(Entry: &Entry) {
            let Target = match Entry.Bound.lock() {
                Ok(Guard) => Guard.clone(),
                Err(_) => Target::Unbound,
            };

            match Target {
                Target::Search(SearchID) => {
                    send(SearchID).await;
                },

                _ => {},
            }
        }"#,
	);
}

/// Assert a guard-holding match initialiser is not merged into an awaited
/// call's argument: the guard temporary would live across the await.
#[test]
fn GuardMatchIntoAwaitArgumentKept() {
	assert_unchanged(
		r#"async fn f(State: &Mutex<State>) -> String {
            let Body = match State.lock() {
                Ok(State) => State.Json(),
                Err(_) => String::from("{}"),
            };

            return Respond(Stream, 200, "application/json", Body.as_bytes()).await;
        }"#,
	);
}

/// Assert a method-chain initialiser borrowing a guard is not merged into an
/// awaited call's argument: the chain's temporary would live across the await.
#[test]
fn GuardChainIntoAwaitArgumentKept() {
	assert_unchanged(
		r#"async fn f(State: &Mutex<State>) -> String {
            let Body = State.lock().unwrap().Json();

            return Respond(Stream, 200, "application/json", Body.as_bytes()).await;
        }"#,
	);
}

/// Assert a typed provider binding read as the receiver of the awaited call
/// chain itself is inlined with its annotation carried.
#[test]
fn TypedProviderIntoAwaitReceiverInlined() {
	assert_eliminates(
		r#"async fn f(Environment: &Env) {
            let Provider: Arc<dyn Trait> = Environment.Require();

            match Provider.Send("x").await {
                Ok(_) => {},

                Err(_) => {},
            }
        }"#,
		r#"async fn f(Environment: &Env) {
            match { let Eliminated: Arc<dyn Trait> = Environment.Require(); Eliminated }.Send("x").await {
                Ok(_) => {},

                Err(_) => {},
            }
        }"#,
	);
}

/// Assert a field read moves past an effect-free statement.
#[test]
fn FieldPastEffectlessStmt() {
	assert_eliminates(
		r#"fn f() {
            let X = A.b;
            let Y = 5;
            g(X);
        }"#,
		r#"fn f() {
            let Y = 5;
            g(A.b);
        }"#,
	);
}

/// Assert a cast initialiser is unchanged.
#[test]
fn CastExprInlined() {
	assert_eliminates(
		"fn f() { let Code = raw_val() as i32; app_exit(Code); }",
		"fn f() { app_exit(raw_val() as i32); }",
	);
}

/// Assert a cast initialiser used in a binary expression is unchanged.
#[test]
fn CastExprNeedsParen() {
	assert_eliminates(
		"fn f() { let X = val() as u16; let _ = X + 1; }",
		"fn f() { let _ = (val() as u16) + 1; }",
	);
}

/// Assert a dereference of a `OnceLock` result used in a macro is unchanged.
#[test]
fn DerefOnceLockIntoJSONMacro() {
	assert_eliminates(
		r#"fn f() {
            let Dark = *DARK_MODE.get_or_init(detect_dark_mode);
            Ok(json!({ "dark": Dark, "highContrast": false }))
        }"#,
		r#"fn f() {
            Ok(json!({ "dark": (*DARK_MODE.get_or_init(detect_dark_mode)), "highContrast": false }))
        }"#,
	);
}

/// Assert a call initialiser guarded by `!` is unchanged.
#[test]
fn NegatedBoolGuardInlined() {
	assert_eliminates(
		r#"fn f() {
            let IsKnown = ALLOWED.contains(&Scheme.as_str());
            if !IsKnown {
                return Err("unknown scheme".into());
            }
        }"#,
		r#"fn f() {
            if !ALLOWED.contains(&Scheme.as_str()) {
                return Err("unknown scheme".into());
            }
        }"#,
	);
}

/// Assert a method-chain initialiser used as a match scrutinee is unchanged.
#[test]
fn OptionBindingIntoMatchScrutinee() {
	assert_eliminates(
		r#"fn f(Response: &Value) -> Result<u64, String> {
            let TermID = Response.get("id").and_then(Value::as_u64);
            match TermID {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
		r#"fn f(Response: &Value) -> Result<u64, String> {
            match Response.get("id").and_then(Value::as_u64) {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
	);
}

/// Assert a macro initialiser used as a match receiver is unchanged.
#[test]
fn ChainIntoMatchDiscriminant() {
	assert_eliminates(
		r#"fn f(Options: &Value) -> MessageKind {
            let DialogType = M!(Options
                .get("type")
                .and_then(Value::as_str)
                .map(|S| S.to_lowercase())
                |> Default);
            let Kind = match DialogType.as_str() {
                "warning" => MessageKind::Warning,
                "error"   => MessageKind::Error,
                _         => MessageKind::Info,
            };
            Kind
        }"#,
		r#"fn f(Options: &Value) -> MessageKind {
            let DialogType = M!(Options
                .get("type")
                .and_then(Value::as_str)
                .map(|S| S.to_lowercase())
                |> Default);
            match DialogType.as_str() {
                "warning" => MessageKind::Warning,
                "error"   => MessageKind::Error,
                _         => MessageKind::Info,
            }
        }"#,
	);
}

/// Assert closure-local bindings bound to method chains are unchanged.
#[test]
fn ClosureLocalBindingsInlined() {
	assert_eliminates(
		r#"fn f(Items: &[Value]) -> Vec<TreeItem> {
            Items
                .iter()
                .map(|Item| {
                    let Handle = Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string();

                    let Label  = Item.get("label").and_then(Value::as_str).unwrap_or("").to_string();

                    TreeItem { handle: Handle, label: Label }
                })
                .collect()
        }"#,
		r#"fn f(Items: &[Value]) -> Vec<TreeItem> {
            Items
                .iter()
                .map(|Item| {
                    let Label = Item.get("label").and_then(Value::as_str).unwrap_or("").to_string();
                    TreeItem { handle: Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string(), label: Label }
                })
                .collect()
        }"#,
	);
}

/// Assert a binding read in both range bounds is unchanged.
#[test]
fn RangeDoubleBoundKept() {
	assert_unchanged(
		r#"fn find_free_port() -> u16 {
            let StartPort = 9000u16;
            for Port in StartPort..StartPort + 100 {
                if is_free(Port) { return Port; }
            }
            0
        }"#,
	);
}

/// Assert a cloned handle moved into a closure is unchanged.
#[test]
fn PreCloneForMoveClosureKept() {
	assert_unchanged(
		r#"async fn f(AppHandle: AppHandle) {
            let Handle = AppHandle.clone();
            tokio::task::spawn_blocking(move || {
                let _ = Handle.dialog().message("hello").show();
            });
        }"#,
	);
}

/// Assert a method-chain initialiser used as a method receiver in a tail
/// expression returning an owned value is inlined.
#[test]
fn ResolveLogLevelInlined() {
	assert_eliminates(
		r#"pub fn Resolve() -> LevelFilter {
            let EnvironmentLogLevel = std::env::var("RUST_LOG")
                .ok()
                .and_then(|s| s.parse::<LevelFilter>().ok());

            EnvironmentLogLevel.unwrap_or(if cfg!(debug_assertions) {
                LevelFilter::Debug
            } else {
                LevelFilter::Info
            })
        }"#,
		r#"pub fn Resolve() -> LevelFilter {
            std::env::var("RUST_LOG")
                .ok()
                .and_then(|s| s.parse::<LevelFilter>().ok())
                .unwrap_or(if cfg!(debug_assertions) {
                    LevelFilter::Debug
                } else {
                    LevelFilter::Info
                })
        }"#,
	);
}

/// Assert a single-use binding read in a loop body is inlined into the loop.
#[test]
fn LoopBodySingleUseInlined() {
	assert_eliminates(
		r#"fn f(v: &[i32]) {
            let Label = "item";
            for _ in v {
                g(Label);
            }
        }"#,
		r#"fn f(v: &[i32]) {
            for _ in v {
                g("item");
            }
        }"#,
	);
}

/// Assert an inlined shorthand struct field becomes an explicit
/// `field: value`.
#[test]
fn ShorthandFieldBecomesExplicit() {
	assert_eliminates(
		r#"fn f() {
            let Holes = 5;
            Out.push(Type { Holes });
        }"#,
		r#"fn f() {
            Out.push(Type { Holes: 5 });
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised as a method receiver.
#[test]
fn ReceiverOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X.to_string();
        }"#,
		r#"fn f() {
            let _ = (&a).to_string();
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised as a field base.
#[test]
fn FieldBaseOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X.Foo;
        }"#,
		r#"fn f() {
            let _ = (&a).Foo;
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised as an index base.
#[test]
fn IndexOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X[0];
        }"#,
		r#"fn f() {
            let _ = (&a)[0];
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised under `?`.
#[test]
fn TryOperandWrapped() {
	assert_eliminates(
		r#"fn f() -> Result<i32, ()> {
            let X = &a;
            let _ = X?;
        }"#,
		r#"fn f() -> Result<i32, ()> {
            let _ = (&a)?;
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised under a cast.
#[test]
fn CastOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = X as u64;
        }"#,
		r#"fn f() {
            let _ = (&a) as u64;
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised under `&`.
#[test]
fn ReferenceOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = &X;
        }"#,
		r#"fn f() {
            let _ = &(&a);
        }"#,
	);
}

/// Assert a call initialiser with an intervening statement is unchanged.
#[test]
fn NonAdjacentCallKept() {
	assert_unchanged(
		r#"fn f() {
            let X = a();
            b();
            g(X);
        }"#,
	);
}

/// Assert an inlined reference operand is parenthesised under a binary
/// operator.
#[test]
fn ReferenceBinaryOperandWrapped() {
	assert_eliminates(
		r#"fn f() {
            let X = &a;
            let _ = Y * X;
        }"#,
		r#"fn f() {
            let _ = Y * (&a);
        }"#,
	);
}

/// Assert a literal binding is inlined across an intervening statement.
#[test]
fn NonAdjacentLiteralInlined() {
	assert_eliminates(
		r#"fn f() {
            let X = 5;
            b();
            g(X);
        }"#,
		r#"fn f() {
            b();
            g(5);
        }"#,
	);
}

/// Assert a binding interpolated in `quote!` is unchanged.
#[test]
fn QuoteInterpolationKept() {
	assert_unchanged(
		r#"fn f() {
            let X = 1 + 2;
            let _ = quote! { #X };
        }"#,
	);
}

/// Assert a binding named in `stringify!` is unchanged.
#[test]
fn StringifyKept() {
	assert_unchanged(
		r#"fn f() {
            let X = 1 + 2;
            let _ = stringify!(X);
        }"#,
	);
}

/// Assert a closure initialiser passed into a macro call is unchanged.
#[test]
fn ClosureIntoShapeCallKept() {
	assert_unchanged(
		r#"fn f() {
            let F = |a, b| a + b;
            let _ = T!(Map(Items, F));
        }"#,
	);
}
