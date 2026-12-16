pub mod storage;

use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{Path, Query, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use pingu_sync::{PushRequest, RegisterDeviceRequest};
use serde::Deserialize;
use tower_http::cors::CorsLayer;

use crate::storage::GatewayState;

#[derive(Debug, Deserialize)]
pub struct PullQuery {
    pub after_seq: Option<i64>,
    pub limit: Option<i64>,
}

async fn auth_middleware(
    State(state): State<Arc<GatewayState>>,
    req: Request,
    next: Next,
) -> Response {
    if let Some(expected) = state.auth_token.as_deref() {
        let provided = req
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(str::trim);

        if provided != Some(expected) {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "Unauthorized: invalid sync token" })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "ok": true,
        "service": "pingu-sync-gateway",
        "version": "0.1.0"
    }))
}

async fn register_device_handler(
    State(state): State<Arc<GatewayState>>,
    Path(workspace_id): Path<String>,
    Json(body): Json<RegisterDeviceRequest>,
) -> Response {
    if storage::validate_segment(&workspace_id).is_err() {
        return (StatusCode::BAD_REQUEST, "Invalid workspace_id").into_response();
    }
    match storage::register_device(&state, &workspace_id, body) {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn push_handler(
    State(state): State<Arc<GatewayState>>,
    Path(workspace_id): Path<String>,
    Json(body): Json<PushRequest>,
) -> Response {
    if storage::validate_segment(&workspace_id).is_err() {
        return (StatusCode::BAD_REQUEST, "Invalid workspace_id").into_response();
    }
    match storage::push_changes(&state, &workspace_id, body) {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn pull_handler(
    State(state): State<Arc<GatewayState>>,
    Path(workspace_id): Path<String>,
    Query(q): Query<PullQuery>,
) -> Response {
    if storage::validate_segment(&workspace_id).is_err() {
        return (StatusCode::BAD_REQUEST, "Invalid workspace_id").into_response();
    }
    let after_seq = q.after_seq.unwrap_or(0);
    let limit = q.limit.unwrap_or(100);
    match storage::pull_changes(&state, &workspace_id, after_seq, limit) {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn put_blob_handler(
    State(state): State<Arc<GatewayState>>,
    Path((workspace_id, filename)): Path<(String, String)>,
    body: Bytes,
) -> Response {
    if body.len() > 15 * 1024 * 1024 {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Blob exceeds 15 MB limit").into_response();
    }
    match storage::put_blob(&state, &workspace_id, &filename, &body) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(storage::GatewayError::InvalidInput(msg)) => {
            (StatusCode::BAD_REQUEST, msg).into_response()
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn get_blob_handler(
    State(state): State<Arc<GatewayState>>,
    Path((workspace_id, filename)): Path<(String, String)>,
) -> Response {
    match storage::get_blob(&state, &workspace_id, &filename) {
        Ok(Some(bytes)) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/octet-stream")],
            bytes,
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(storage::GatewayError::InvalidInput(msg)) => {
            (StatusCode::BAD_REQUEST, msg).into_response()
        }
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub fn build_router(state: Arc<GatewayState>) -> Router {
    let protected = Router::new()
        .route("/api/v1/health", get(health))
        .route(
            "/api/v1/workspaces/{workspace_id}/devices/register",
            post(register_device_handler),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/sync/push",
            post(push_handler),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/sync/pull",
            get(pull_handler),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/blobs/{filename}",
            put(put_blob_handler).get(get_blob_handler),
        )
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .layer(CorsLayer::permissive())
        .with_state(state);

    protected
}
