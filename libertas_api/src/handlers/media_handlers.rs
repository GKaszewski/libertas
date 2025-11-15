use axum::{
    Router,
    extract::{DefaultBodyLimit, Multipart, Path, Query, Request, State},
    http::{
        StatusCode,
        header::{CONTENT_DISPOSITION, CONTENT_TYPE},
    },
    response::{IntoResponse, Json},
    routing::{get, post},
};
use futures::TryStreamExt;
use libertas_core::{
    error::CoreError, media_utils::strip_metadata_from_bytes, schema::UploadMediaData,
};
use std::{io, path::PathBuf};
use tokio::fs;

use tower::ServiceExt;
use tower_http::services::ServeFile;
use uuid::Uuid;

use crate::{
    error::ApiError,
    extractors::query_options::ApiListMediaOptions,
    middleware::auth::{OptionalUserId, UserId},
    schema::{
        MediaDetailsResponse, MediaResponse, PaginatedResponse, ServeFileQuery,
        map_paginated_response,
    },
    state::AppState,
};

pub fn media_routes(max_upload_size: usize) -> Router<AppState> {
    Router::new()
        .route("/", post(upload_media).get(list_user_media))
        .route("/{id}", get(get_media_details).delete(delete_media))
        .route("/{id}/file", get(get_media_file))
        .route("/{id}/thumbnail", get(get_media_thumbnail))
        .layer(DefaultBodyLimit::max(max_upload_size))
}

async fn upload_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<MediaResponse>), ApiError> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| CoreError::Validation(format!("Multipart error: {}", e)))?
        .ok_or(ApiError::from(CoreError::Validation(
            "No file provided in 'file' field".to_string(),
        )))?;

    let filename = field.file_name().unwrap_or("unknown_file").to_string();
    let mime_type = field
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_string();

    let stream = field.map_err(|e| io::Error::new(io::ErrorKind::Other, e));

    let boxed_stream: Box<
        dyn futures::Stream<Item = Result<bytes::Bytes, std::io::Error>> + Send + Unpin,
    > = Box::new(stream);

    let upload_data = UploadMediaData {
        owner_id: user_id,
        filename,
        mime_type,
        stream: boxed_stream,
    };

    let media = state.media_service.upload_media(upload_data).await?;

    Ok((StatusCode::CREATED, Json(media.into())))
}

async fn get_media_file(
    State(state): State<AppState>,
    OptionalUserId(user_id): OptionalUserId,
    Path(media_id): Path<Uuid>,
    Query(query): Query<ServeFileQuery>,
    request: Request,
) -> Result<impl IntoResponse, ApiError> {
    let media = state
        .media_service
        .get_media_for_serving(media_id, user_id)
        .await?;

    let full_path = PathBuf::from(&state.config.media_library_path).join(&media.storage_path);

    match query.strip {
        true => {
            let file_bytes = fs::read(&full_path).await.map_err(|e| {
                ApiError::from(CoreError::Io(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("File not found at {}: {}", full_path.display(), e),
                )))
            })?;

            let body = strip_metadata_from_bytes(file_bytes, &media.mime_type).await?;
            let disposition = format!("inline; filename=\"{}\"", media.original_filename);
            let response = (
                StatusCode::OK,
                [
                    (CONTENT_TYPE, media.mime_type),
                    (CONTENT_DISPOSITION, disposition),
                ],
                body,
            )
                .into_response();
            Ok(response)
        }
        false => ServeFile::new(full_path)
            .oneshot(request)
            .await
            .map_err(|e| {
                ApiError::from(CoreError::Io(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("File not found: {}", e),
                )))
            })
            .map(|res| res.into_response()),
    }
}

async fn get_media_thumbnail(
    State(state): State<AppState>,
    OptionalUserId(user_id): OptionalUserId,
    Path(media_id): Path<Uuid>,
    request: Request,
) -> Result<impl IntoResponse, ApiError> {
    let thumbnail_path = state
        .media_service
        .get_media_thumbnail_path(media_id, user_id)
        .await?;

    let full_path = PathBuf::from(&thumbnail_path);

    ServeFile::new(full_path)
        .oneshot(request)
        .await
        .map_err(|e| {
            ApiError::from(CoreError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                format!("File not found: {}", e),
            )))
        })
}

async fn get_media_details(
    State(state): State<AppState>,
    OptionalUserId(user_id): OptionalUserId,
    Path(id): Path<Uuid>,
) -> Result<Json<MediaDetailsResponse>, ApiError> {
    let bundle = state.media_service.get_media_details(id, user_id).await?;
    let response = MediaDetailsResponse::from(bundle);
    Ok(Json(response))
}

async fn delete_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state.media_service.delete_media(id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_user_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    ApiListMediaOptions(options): ApiListMediaOptions,
) -> Result<Json<PaginatedResponse<MediaResponse>>, ApiError> {
    let core_paginated_result = state
        .media_service
        .list_user_media(user_id, options)
        .await?;

    let api_response = map_paginated_response(core_paginated_result);
    Ok(Json(api_response))
}
