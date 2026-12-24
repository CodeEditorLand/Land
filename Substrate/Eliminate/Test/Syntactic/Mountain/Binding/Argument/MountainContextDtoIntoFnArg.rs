//! # Eliminate::Test::Syntactic::MountainContextDtoIntoFnArg: Assert `?`, call and macro initialisers passed to one call are unchanged.

#[test]
fn Fn() {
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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
