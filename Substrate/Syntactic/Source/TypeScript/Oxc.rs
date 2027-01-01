//! # Syntactic::TypeScript::Oxc: the one raw-toolkit re-export boundary
//!
//! ## Contract
//!
//! - Every Element that needs raw OXC AST nodes, allocator, spans, semantic
//!   data, codegen, parser, transformer, tsrs or lightningcss items MUST import
//!   them through this module, `Traverse`, `Parse`, `Emit`, `Rewrite`, `Bind`
//!   or `Validate`, never from the upstream crate names directly.
//! - Every item below is the upstream item re-exported unchanged, so type
//!   identity is preserved: `Oxc::Ast::ast::Program` is
//!   `oxc_ast::ast::Program`, `Oxc::CSS::stylesheet::StyleSheet` is
//!   `lightningcss::stylesheet::StyleSheet`, and so on.
//! - `Ast` mirrors the `oxc_ast` crate root (`ast::*`, `builder::AstBuilder`,
//!   `AstKind`, ...). `Allocator` items (`Allocator`, `Vec`, `Box`, ...) and
//!   span items (`Span`, `SPAN`, `SourceType`, `GetSpan`, ...) are flat on
//!   `Oxc`. `Codegen`, `Semantic`, `Syntax`, `Parser`, `Transformer`,
//!   `Diagnostics` and `SourceMap` mirror their crates. `CSS` mirrors
//!   `lightningcss` (including the `visit_types!` macro). `Tsrs` nests the tsrs
//!   crates by name.
//! - `Traverse::{Visit, VisitMut, walk, walk_mut}` is the one visitor import; a
//!   file that only needs a visitor never names an `oxc_*` crate.
//!
//! ## Limits
//!
//! - Re-export boundary only. Behaviour belongs in `Parse`, `Traverse`,
//!   `Rewrite`, `Emit`, `Bind`, `Machine` or `Validate`; a consumer that needs
//!   raw nodes uses this boundary until a typed facade operation exists.
//! - Consumers keep their own `Cargo.toml` entries only until their direct
//!   imports are gone; the `oxc-facade` Maintain validator ratchets the count.

/// Raw `oxc_ast` root: `ast::*`, `builder::AstBuilder`, `AstKind`, ...
pub mod Ast {
	pub use oxc_ast::*;
}

/// Raw `oxc_codegen` items: `Codegen`, `CodegenOptions`, `Context`, `Gen`, ...
pub mod Codegen {
	pub use oxc_codegen::*;
}

/// Raw `oxc_semantic` items: `SemanticBuilder`, `Scoping`, `AstNodes`, ...
pub mod Semantic {
	pub use oxc_semantic::*;
}

/// Raw `oxc_syntax` modules: `scope::ScopeFlags`, `symbol::SymbolId`, ...
pub mod Syntax {
	pub use oxc_syntax::*;
}

/// Raw `oxc_parser` items: `Parser`, `ParserReturn`, `ParseOptions`, ...
pub mod Parser {
	pub use oxc_parser::*;
}

/// Raw `oxc_transformer` items.
pub mod Transformer {
	pub use oxc_transformer::*;
}

/// Raw `oxc_diagnostics` items.
pub mod Diagnostics {
	pub use oxc_diagnostics::*;
}

/// Raw `oxc_sourcemap` items: `SourceMap`, `Token`, `SourceMapBuilder`, ...
pub mod SourceMap {
	pub use oxc_sourcemap::*;
}

/// Raw `lightningcss` items: `stylesheet`, `rules`, `targets`, `visitor`,
/// the `visit_types!` macro, the `bundler` module, and the rest of its crate root.
pub mod CSS {
	pub use lightningcss::*;

	pub use lightningcss::bundler;
}

/// Raw tsrs items used by typecheck, NLS and build-time script consumers.
pub mod Tsrs {
	/// `tsrs_ast` items.
	pub mod Ast {
		pub use tsrs_ast::*;
	}

	/// `tsrs_contentmapper` items.
	pub mod Contentmapper {
		pub use tsrs_contentmapper::*;
	}

	/// `tsrs_core` items, including the `P` pointer handle and `context`.
	pub mod Core {
		pub use tsrs_core::*;
	}

	/// `tsrs_diagnostics` items.
	pub mod Diagnostics {
		pub use tsrs_diagnostics::*;
	}

	/// `tsrs_execute` modules: `execute`, `sys`, `tsc`, ...
	pub mod Execute {
		pub use tsrs_execute::*;
	}

	/// `tsrs_scanner` items.
	pub mod Scanner {
		pub use tsrs_scanner::*;
	}

	/// `tsrs_vfs` items: `FS`, ...
	pub mod Vfs {
		pub use tsrs_vfs::*;
	}
}

pub use oxc_allocator::*;

pub use oxc_span::*;
