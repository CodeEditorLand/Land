//! # Store::Notice: what an Element announces, and how it asks
//!
//! ## What this is
//!
//! The macro that generates an Element's *Notice*: its name, the artefacts it needs,
//! and a `Poll` that **delegates** to `Store::Poll` - the one function that reads the
//! store.
//!
//! ## Why it exists
//!
//! Every Element would otherwise hand-write the same poller against the same tables -
//! four copies of one question, each free to drift. The Notice is generated once from
//! a declaration, so the asking is identical everywhere and an Element adds nothing
//! but its name and its needs.
//!
//! ## What it refuses
//!
//! - Reading inside the macro: the generated `Poll` delegates. Inlining the query
//!   resolves `redb` at the *expansion site*, so every Element would need its own
//!   `redb` dependency and its own copy of the answer - and the first Element without
//!   it would fail to compile for a reason unrelated to its own code.
//! - A Notice whose needs are left unstated: an Element that requires nothing says so
//!   explicitly (`Needs: []`), because "asks for nothing" and "forgot to declare" look
//!   the same at runtime and only one of them is correct.

/// The variant a need carries, or the empty string when it states none.
///
/// A helper rather than a second macro rule: two rules would make `Needs: []` match
/// both and the invocation ambiguous.
#[macro_export]
macro_rules! Variant_Or_Empty {
	() => {
		""
	};

	($Variant:expr) => {
		$Variant
	};
}

/// Generate an Element's Notice.
///
/// ```ignore
/// Store::Notice! {
///     Element: "Mountain",
///     Needs: [("Rest", "Tree", "Server"), ("Sky", "Pages")],
/// }
/// ```
///
/// A need is `(producer, kind)` or `(producer, kind, variant)`; omitting the variant
/// means "any". Expands to `pub mod Notice` with `Element`, `Needs` and `Poll(Store)`.
#[macro_export]
macro_rules! Notice {
	(
		Element: $Element:expr,
		Needs: [$(($From:expr, $Kind:expr $(, $Variant:expr)?)),* $(,)?] $(,)?
	) => {
		pub mod Notice {
			/// The Element this Notice belongs to.
			pub const Element:&str = $Element;

			/// The artefacts it needs before it can run.
			pub const Needs:&[$crate::Poll::Need<'static>] = &[$(
				$crate::Poll::Need {
					From:$From,

					Kind:$Kind,

					Variant:$crate::Variant_Or_Empty!($($Variant)?),
				}
			),*];

			/// Ask the store whether this Element can run.
			///
			/// Reads only: a Notice that wrote would make its own answer depend on
			/// having already run.
			pub fn Poll(
				Store:&::std::path::Path,
			) -> ::std::result::Result<$crate::Poll::Readiness, ::std::string::String> {
				$crate::Poll::Fn(Store, Needs)
			}
		}
	};
}
