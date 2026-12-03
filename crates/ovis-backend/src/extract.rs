//! Extractors that fail loudly.
//!
//! Axum's built-in `Query`/`Json` rejections produce a bare text body with no
//! error code. These wrappers reuse the standard extractors and map their
//! rejections into the OVIS error envelope, so a client sees
//! `{"error": {"code": "BAD_REQUEST", …}}` for a typo'd parameter exactly as it
//! does for every other 400.
//!
//! The query types themselves carry `#[serde(deny_unknown_fields)]`, which is
//! what turns `?sortt=updated_desc` into a 400 instead of a silently ignored
//! parameter and a confusingly ordered page.

use axum::body::Bytes;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::Extensions;
use axum::response::Response;

use crate::error::{AppError, RequestId};

fn req_id_from_extensions(extensions: &Extensions) -> String {
    extensions
        .get::<RequestId>()
        .map(|r| r.0.clone())
        .unwrap_or_else(|| "-".to_string())
}

fn reject_json(req_id: &str, rejection: JsonRejection) -> Response {
    AppError::BadRequest(describe_json_rejection(&rejection)).into_response_with_id(req_id)
}

/// `Query<T>` with an OVIS-shaped rejection.
#[derive(Debug, Clone, Copy, Default)]
pub struct Query<T>(pub T);

impl<T, S> FromRequestParts<S> for Query<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        match axum::extract::Query::<T>::from_request_parts(parts, state).await {
            Ok(axum::extract::Query(value)) => Ok(Query(value)),
            Err(rejection) => {
                let req_id = req_id_from_extensions(&parts.extensions);
                Err(AppError::BadRequest(describe_query_rejection(&rejection))
                    .into_response_with_id(&req_id))
            }
        }
    }
}

/// `Json<T>` with an OVIS-shaped rejection.
#[derive(Debug, Clone, Copy, Default)]
pub struct Json<T>(pub T);

impl<T, S> FromRequest<S> for Json<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let req_id = req_id_from_extensions(request.extensions());

        match axum::Json::<T>::from_request(request, state).await {
            Ok(axum::Json(value)) => Ok(Json(value)),
            Err(rejection) => Err(reject_json(&req_id, rejection)),
        }
    }
}

/// Optional `Json<T>` with an OVIS-shaped rejection.
///
/// An empty body (with or without `Content-Type: application/json`) yields
/// `OptionalJson(None)`. Any non-empty body is buffered under Axum's
/// `DefaultBodyLimit` and parsed with [`axum::Json::from_bytes`], mapping
/// buffering or deserialization failures into the standard `BAD_REQUEST`
/// envelope.
#[derive(Debug, Clone, Copy, Default)]
pub struct OptionalJson<T>(pub Option<T>);

impl<T, S> FromRequest<S> for OptionalJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let req_id = req_id_from_extensions(request.extensions());

        let bytes = match Bytes::from_request(request, state).await {
            Ok(bytes) => bytes,
            Err(rejection) => return Err(reject_json(&req_id, rejection.into())),
        };

        if bytes.is_empty() {
            return Ok(Self(None));
        }

        match axum::Json::<T>::from_bytes(&bytes) {
            Ok(axum::Json(value)) => Ok(Self(Some(value))),
            Err(rejection) => Err(reject_json(&req_id, rejection)),
        }
    }
}

fn describe_query_rejection(rejection: &QueryRejection) -> String {
    let detail = rejection.body_text();
    if detail.contains("unknown field") {
        format!("{detail}. Query parameters are validated strictly; check for a typo.")
    } else {
        detail
    }
}

fn describe_json_rejection(rejection: &JsonRejection) -> String {
    match rejection {
        JsonRejection::JsonDataError(e) => e.body_text(),
        JsonRejection::JsonSyntaxError(e) => e.body_text(),
        JsonRejection::MissingJsonContentType(_) => {
            "expected a request body with Content-Type: application/json".into()
        }
        other => other.body_text(),
    }
}

/// Percent-decode a wildcard-captured document id.
///
/// Document ids are URLs, so clients percent-encode them into the path. Axum
/// hands back the raw segment; this turns `https%3A%2F%2Fa%2Fb` back into
/// `https://a/b`. An already-decoded id passes through unchanged, which keeps
/// hand-written `curl` calls working.
pub fn decode_path_id(raw: &str) -> String {
    let trimmed = raw.trim_start_matches('/');
    percent_encoding::percent_decode_str(trimmed)
        .decode_utf8_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoded_document_ids_round_trip() {
        assert_eq!(
            decode_path_id("https%3A%2F%2Fexample.com%2Fa%3Fb%3D1"),
            "https://example.com/a?b=1"
        );
    }

    #[test]
    fn an_unencoded_id_passes_through() {
        // axum's `{*id}` wildcard captures the rest of the path verbatim, so a
        // hand-typed URL arrives already readable.
        assert_eq!(
            decode_path_id("https://example.com/a"),
            "https://example.com/a"
        );
        assert_eq!(
            decode_path_id("/https://example.com/a"),
            "https://example.com/a"
        );
    }

    #[test]
    fn ids_with_spaces_and_unicode_decode() {
        assert_eq!(decode_path_id("a%20b"), "a b");
        assert_eq!(decode_path_id("caf%C3%A9"), "café");
    }

    #[test]
    fn invalid_percent_escapes_do_not_panic() {
        // Malformed input must degrade, not abort the request handler.
        assert_eq!(decode_path_id("%zz"), "%zz");
        assert_eq!(decode_path_id("%"), "%");
    }

    #[derive(Debug, serde::Deserialize, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct SampleBody {
        #[serde(default)]
        flag: bool,
    }

    async fn call_optional_json(
        request: axum::http::Request<axum::body::Body>,
        limit: Option<usize>,
    ) -> (axum::http::StatusCode, serde_json::Value) {
        use axum::extract::DefaultBodyLimit;
        use http_body_util::BodyExt;
        use tower::ServiceExt;

        let mut app = axum::Router::new().route(
            "/",
            axum::routing::post(|OptionalJson(body): OptionalJson<SampleBody>| async move {
                axum::Json(serde_json::json!({
                    "present": body.is_some(),
                    "flag": body.map(|b| b.flag).unwrap_or(false),
                }))
            }),
        );
        if let Some(max) = limit {
            app = app.layer(DefaultBodyLimit::max(max));
        }

        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        (status, json)
    }

    #[tokio::test]
    async fn optional_json_handles_empty_valid_invalid_and_oversized_bodies() {
        use axum::body::Body;
        use axum::http::{Request, StatusCode};

        // Empty body without Content-Type -> None.
        let (status, json) = call_optional_json(
            Request::builder()
                .method("POST")
                .uri("/")
                .body(Body::empty())
                .unwrap(),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json, serde_json::json!({ "present": false, "flag": false }));

        // Empty body with Content-Type: application/json -> None.
        let (status, json) = call_optional_json(
            Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::empty())
                .unwrap(),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json, serde_json::json!({ "present": false, "flag": false }));

        // Valid JSON with Content-Type -> Some(value).
        let (status, json) = call_optional_json(
            Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"flag": true}"#))
                .unwrap(),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json, serde_json::json!({ "present": true, "flag": true }));

        // Valid JSON without Content-Type -> Some(value).
        let (status, json) = call_optional_json(
            Request::builder()
                .method("POST")
                .uri("/")
                .body(Body::from(r#"{"flag": true}"#))
                .unwrap(),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json, serde_json::json!({ "present": true, "flag": true }));

        // Invalid JSON (syntax, unknown field, wrong type, whitespace-only) -> 400 BAD_REQUEST.
        for bad in ["{bad", r#"{"unknown": true}"#, r#"{"flag": "yes"}"#, "   "] {
            let mut req = Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::from(bad))
                .unwrap();
            req.extensions_mut().insert(RequestId("req-123".into()));
            let (status, json) = call_optional_json(req, None).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "payload: {bad}");
            assert_eq!(json["error"]["code"], "BAD_REQUEST", "payload: {bad}");
            assert_eq!(json["error"]["req_id"], "req-123", "payload: {bad}");
        }

        // Body exceeding DefaultBodyLimit -> 400 BAD_REQUEST via BytesRejection.
        let (status, json) = call_optional_json(
            Request::builder()
                .method("POST")
                .uri("/")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"flag": true}"#))
                .unwrap(),
            Some(4),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["error"]["code"], "BAD_REQUEST");
    }
}
