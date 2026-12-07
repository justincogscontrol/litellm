use axum::{
    Json,
    extract::{MatchedPath, Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use litellm_gateway_auth::Auth;
use litellm_gateway_inference::{Error, Refusal};

use crate::host::RustRows;

const MESSAGES: &str = "/v1/messages";

/// `litellm_gateway_auth::authenticate`, with a `/v1/messages` caller it refuses answered in the
/// Anthropic envelope Python's `ProxyException` handler gives a refusal raised while it
/// authenticates.
pub(crate) async fn authenticate(
    auth: State<Auth<RustRows>>,
    request: Request,
    next: Next,
) -> Response {
    let messages = request
        .extensions()
        .get::<MatchedPath>()
        .is_some_and(|path| path.as_str() == MESSAGES);
    let request_id = request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let error = match litellm_gateway_auth::authenticate(auth, request, next).await {
        Ok(response) => return response,
        Err(error) if !messages => return error.into_response(),
        Err(error) => error,
    };
    let status = error.status();
    let refused = Error::Refused(Refusal {
        at_authentication: true,
        ..Refusal::new(status, error.to_string())
    });
    (status, Json(refused.body(request_id.as_deref()))).into_response()
}
