use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
};
use libertas_core::schema::{
    AddMediaToAlbumData, CreateAlbumData, RemoveMediaFromAlbumRequest, ShareAlbumData,
    UpdateAlbumData,
};
use uuid::Uuid;

use crate::{
    error::ApiError,
    middleware::auth::UserId,
    schema::{
        AddMediaToAlbumRequest, AlbumResponse, CreateAlbumRequest, MediaResponse,
        SetThumbnailRequest, ShareAlbumRequest, UpdateAlbumRequest,
    },
    state::AppState,
};

async fn create_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Json(payload): Json<CreateAlbumRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let album_data = CreateAlbumData {
        owner_id: user_id,
        name: &payload.name,
        description: payload.description.as_deref(),
        is_public: payload.is_public.unwrap_or(false),
    };

    let album = state.album_service.create_album(album_data).await?;
    let album_response = AlbumResponse::from(album);
    Ok((StatusCode::CREATED, Json(album_response)))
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

async fn set_album_thumbnail(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
    Json(payload): Json<SetThumbnailRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .album_service
        .set_album_thumbnail(album_id, payload.media_id, user_id)
        .await?;
    Ok(StatusCode::OK)
}

async fn get_media_for_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
) -> Result<Json<Vec<MediaResponse>>, ApiError> {
    let media_list = state
        .album_service
        .get_album_media(album_id, user_id)
        .await?;

    let response = media_list.into_iter().map(MediaResponse::from).collect();

    Ok(Json(response))
}

async fn remove_media_from_album(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(album_id): Path<Uuid>,
    Json(payload): Json<RemoveMediaFromAlbumRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .album_service
        .remove_media_from_album(album_id, &payload.media_ids, user_id)
        .await?;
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
        .route("/{id}/thumbnail", put(set_album_thumbnail))
        .route(
            "/{id}/media",
            post(add_media_to_album)
                .get(get_media_for_album)
                .delete(remove_media_from_album),
        )
        .route("/{id}/share", post(share_album))
}
