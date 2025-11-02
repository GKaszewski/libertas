use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use libertas_core::{
    models::{Album, AlbumPermission},
    schema::{AddMediaToAlbumData, CreateAlbumData, ShareAlbumData, UpdateAlbumData},
};
use serde::{Deserialize, Serialize};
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

#[derive(Deserialize)]
pub struct ShareAlbumRequest {
    target_user_id: Uuid,
    permission: AlbumPermission,
}

async fn share_album(
    State(state): State<AppState>,
    UserId(owner_id): UserId,
    Path(album_id): Path<Uuid>,
    Json(payload): Json<ShareAlbumRequest>,
) -> Result<StatusCode, ApiError> {
    let data = ShareAlbumData {
        album_id,
        target_user_id: payload.target_user_id,
        permission: payload.permission,
    };

    state.album_service.share_album(data, owner_id).await?;

    Ok(StatusCode::OK)
}

#[derive(Serialize)]
pub struct AlbumResponse {
    id: Uuid,
    owner_id: Uuid,
    name: String,
    description: Option<String>,
    is_public: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<Album> for AlbumResponse {
    fn from(album: Album) -> Self {
        Self {
            id: album.id,
            owner_id: album.owner_id,
            name: album.name,
            description: album.description,
            is_public: album.is_public,
            created_at: album.created_at,
            updated_at: album.updated_at,
        }
    }
}

#[derive(Deserialize)]
pub struct UpdateAlbumRequest {
    name: Option<String>,
    description: Option<Option<String>>,
    is_public: Option<bool>,
}

async fn list_user_albums(
    State(state): State<AppState>,
    UserId(user_id): UserId,
) -> Result<Json<Vec<AlbumResponse>>, ApiError> {
    let albums = state.album_service.list_user_albums(user_id).await?;
    let response = albums.into_iter().map(AlbumResponse::from).collect();
    Ok(Json(response))
}

async fn get_album_details(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
) -> Result<Json<AlbumResponse>, ApiError> {
    let album = state
        .album_service
        .get_album_details(album_id, user_id)
        .await?;
    Ok(Json(album.into()))
}

async fn update_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
    Json(payload): Json<UpdateAlbumRequest>,
) -> Result<Json<AlbumResponse>, ApiError> {
    let data = UpdateAlbumData {
        name: payload.name.as_deref(),
        description: payload.description.as_ref().map(|opt_s| opt_s.as_deref()),
        is_public: payload.is_public,
    };
    let album = state
        .album_service
        .update_album(album_id, user_id, data)
        .await?;
    Ok(Json(album.into()))
}

async fn delete_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.album_service.delete_album(album_id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn album_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_album).get(list_user_albums))
        .route(
            "/{id}",
            get(get_album_details)
                .put(update_album)
                .delete(delete_album),
        )
        .route("/{id}/media", post(add_media_to_album))
        .route("/{id}/share", post(share_album))
}
