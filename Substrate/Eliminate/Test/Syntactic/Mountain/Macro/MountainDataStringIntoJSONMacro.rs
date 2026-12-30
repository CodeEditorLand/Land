//! # Eliminate::Test::Syntactic::MountainDataStringIntoJSONMacro: Assert a single-use binding read inside a macro call is unchanged.

#[test]
fn Fn() {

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

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
