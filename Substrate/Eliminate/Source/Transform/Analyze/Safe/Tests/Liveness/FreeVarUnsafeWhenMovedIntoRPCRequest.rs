//! # Eliminate::Transform::Analyze::Safe::Tests::FreeVarUnsafeWhenMovedIntoRPCRequest: A request struct that moves the variable before the log line keeps the
//!
//! clone out of the inliner.

use syn::{Expr, Stmt};
use crate::Transform::Analyze::Safe::Fn;
use crate::Transform::Analyze::Safe::Support::Measure::NodeCount;

use crate::Transform::Analyze::Safe::Tests::Support::ParseExpr::Fn as ParseExpr;
use crate::Transform::Analyze::Safe::Tests::Support::ParseStmts::Fn as ParseStmts;

#[test]
fn Fn() {
	// The request struct moves `path` before the log line reads it.
	let Between = ParseStmts(
		r#"fn f() {
                client
                    .get_file_info(Request::new(FileInfoRequest {
                        request_id,
                        path,
                    }))
                    .await;
            }"#,
	);

	assert!(!crate::Transform::Analyze::Live::Fn::Fn(
		&ParseExpr("path.clone()"),
		&Between
	));
}
