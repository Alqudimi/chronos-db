mod models;
mod storage;

use ax_server::handle_error;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use uuid::Uuid;
use chrono::Utc;
use crate::models::{Snapshot, Branch, CreateSnapshotRequest, CreateBranchRequest};
use crate::storage::Storage;
use tower_http::cors::CorsLayer;

struct AppState {
    storage: Storage,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let storage = Storage::new("chronos_data").expect("Failed to open storage");
    let state = Arc::new(AppState { storage });

    let app = Router::new()
        .route("/branches", post(create_branch).get(list_branches))
        .route("/branches/:id", get(get_branch))
        .route("/snapshots", post(create_snapshot))
        .route("/snapshots/:id", get(get_snapshot))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("ChronosDB listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn create_branch(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateBranchRequest>,
) -> Result<Json<Branch>, (StatusCode, String)> {
    let branch = Branch {
        id: Uuid::new_v4(),
        name: payload.name,
        head_id: payload.source_snapshot_id,
        created_at: Utc::now(),
    };

    state.storage.save_branch(&branch).map_err(handle_error)?;
    Ok(Json(branch))
}

async fn list_branches(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Branch>>, (StatusCode, String)> {
    let branches = state.storage.list_branches().map_err(handle_error)?;
    Ok(Json(branches))
}

async fn get_branch(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Branch>, (StatusCode, String)> {
    let branch = state.storage.get_branch(id).map_err(handle_error)?
        .ok_or((StatusCode::NOT_FOUND, "Branch not found".to_string()))?;
    Ok(Json(branch))
}

async fn create_snapshot(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSnapshotRequest>,
) -> Result<Json<Snapshot>, (StatusCode, String)> {
    let snapshot = Snapshot {
        id: Uuid::new_v4(),
        parent_id: payload.parent_id,
        branch_id: payload.branch_id,
        timestamp: Utc::now(),
        metadata: payload.metadata,
        data: payload.data,
    };

    state.storage.save_snapshot(&snapshot).map_err(handle_error)?;
    Ok(Json(snapshot))
}

async fn get_snapshot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Snapshot>, (StatusCode, String)> {
    let snapshot = state.storage.get_snapshot(id).map_err(handle_error)?
        .ok_or((StatusCode::NOT_FOUND, "Snapshot not found".to_string()))?;
    Ok(Json(snapshot))
}

mod ax_server {
    use axum::http::StatusCode;
    pub fn handle_error(err: anyhow::Error) -> (StatusCode, String) {
        (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
    }
}
