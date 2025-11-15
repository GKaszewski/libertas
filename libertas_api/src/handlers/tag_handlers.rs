use axum::{Json, Router, extract::{Path, State}, http::StatusCode, response::IntoResponse, routing::{delete, post}};
use uuid::Uuid;

use crate::{error::ApiError, middleware::auth::UserId, schema::{MediaTagsRequest, TagResponse}, state::AppState};

pub fn tag_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(add_tags_to_media).get(list_tags_for_media))
        .route(
            "/{tag_name}",
            delete(remove_tag_from_media),
        )
}

async fn add_tags_to_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(media_id): Path<Uuid>,
    Json(payload): Json<MediaTagsRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let tags = state
        .tag_service
        .add_tags_to_media(media_id, &payload.tags, user_id)
        .await?;

    let response: Vec<TagResponse> = tags.into_iter().map(TagResponse::from).collect();
    Ok((StatusCode::CREATED, Json(response)))
}

async fn list_tags_for_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(media_id): Path<Uuid>,
) -> Result<Json<Vec<TagResponse>>, ApiError> {
    let tags = state
        .tag_service
        .list_tags_for_media(media_id, user_id)
        .await?;
    let response = tags.into_iter().map(TagResponse::from).collect();
    Ok(Json(response))
}

async fn remove_tag_from_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path((media_id, tag_name)): Path<(Uuid, String)>,
) -> Result<StatusCode, ApiError> {
    state
        .tag_service
        .remove_tags_from_media(media_id, &[tag_name], user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}