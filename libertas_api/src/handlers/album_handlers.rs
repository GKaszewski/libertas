use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
};
use libertas_core::schema::{AddMediaToAlbumData, CreateAlbumData};
use serde::Deserialize;
use uuid::Uuid;

use crate::{error::ApiError, middleware::auth::UserId, state::AppState};

#[derive(Deserialize)]
pub struct CreateAlbumRequest {
    name: String,
    description: Option<String>,
    is_public: Option<bool>,
}

async fn create_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Json(payload): Json<CreateAlbumRequest>,
) -> Result<StatusCode, ApiError> {
    let album_data = CreateAlbumData {
        owner_id: user_id,
        name: &payload.name,
        description: payload.description.as_deref(),
        is_public: payload.is_public.unwrap_or(false),
    };

    state.album_service.create_album(album_data).await?;

    Ok(StatusCode::CREATED)
}

#[derive(Deserialize)]
pub struct AddMediaToAlbumRequest {
    media_ids: Vec<Uuid>,
}

async fn add_media_to_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
    Json(payload): Json<AddMediaToAlbumRequest>,
) -> Result<StatusCode, ApiError> {
    let data = AddMediaToAlbumData {
        album_id,
        media_ids: payload.media_ids,
    };

    state
        .album_service
        .add_media_to_album(data, user_id)
        .await?;

    Ok(StatusCode::OK)
}

pub fn album_routes() -> Router<AppState> {
    Router::new()
        .route("/", axum::routing::post(create_album))
        .route("/{album_id}/media", axum::routing::post(add_media_to_album))
}
