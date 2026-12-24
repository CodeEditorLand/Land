//! # Eliminate::Transform::Test::URLPatternInlined: Two chained bindings around `?` inline into the call argument.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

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
