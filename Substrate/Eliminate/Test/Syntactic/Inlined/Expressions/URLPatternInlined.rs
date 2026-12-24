//! # Eliminate::Test::Syntactic::URLPatternInlined: (13) URL-parsing two-step pattern: method calls are kept.

#[test]
fn Fn() {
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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
