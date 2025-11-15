use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post, put},
};

use uuid::Uuid;

use crate::{
    error::ApiError,
    extractors::query_options::ApiListMediaOptions,
    middleware::auth::UserId,
    schema::{
        AssignFaceRequest, CreatePersonRequest, FaceRegionResponse, MediaResponse,
        MergePersonRequest, PaginatedResponse, PersonResponse, SetPersonThumbnailRequest,
        SharePersonRequest, UpdatePersonRequest, map_paginated_response,
    },
    state::AppState,
};

pub fn people_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_people).post(create_person))
        .route(
            "/{person_id}",
            get(get_person).put(update_person).delete(delete_person),
        )
        .route(
            "/{person_id}/share",
            post(share_person).delete(unshare_person),
        )
        .route("/{person_id}/merge", post(merge_person))
        .route("/{person_id}/thumbnail", put(set_person_thumbnail))
        .route("/cluster", post(cluster_faces))
        .route("/{person_id}/media", get(list_media_for_person))
}

pub fn face_routes() -> Router<AppState> {
    Router::new()
        .route("/media/{media_id}/faces", get(list_faces_for_media))
        .route("/faces/{face_id}/person", put(assign_face_to_person))
}

async fn create_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Json(payload): Json<CreatePersonRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let person = state
        .person_service
        .create_person(&payload.name, user_id)
        .await?;
    Ok((StatusCode::CREATED, Json(PersonResponse::from(person))))
}

async fn get_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
) -> Result<Json<PersonResponse>, ApiError> {
    let person = state.person_service.get_person(person_id, user_id).await?;
    Ok(Json(PersonResponse::from(person)))
}

async fn list_people(
    State(state): State<AppState>,
    UserId(user_id): UserId,
) -> Result<Json<Vec<PersonResponse>>, ApiError> {
    let people = state.person_service.list_people(user_id).await?;
    let response = people.into_iter().map(PersonResponse::from).collect();
    Ok(Json(response))
}

async fn update_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
    Json(payload): Json<UpdatePersonRequest>,
) -> Result<Json<PersonResponse>, ApiError> {
    let person = state
        .person_service
        .update_person(person_id, &payload.name, user_id)
        .await?;
    Ok(Json(PersonResponse::from(person)))
}

async fn delete_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    state
        .person_service
        .delete_person(person_id, user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn share_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
    Json(payload): Json<SharePersonRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .person_service
        .share_person(
            person_id,
            payload.target_user_id,
            payload.permission,
            user_id,
        )
        .await?;
    Ok(StatusCode::OK)
}

async fn unshare_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
    Json(payload): Json<SharePersonRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .person_service
        .unshare_person(person_id, payload.target_user_id, user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_faces_for_media(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(media_id): Path<Uuid>,
) -> Result<Json<Vec<FaceRegionResponse>>, ApiError> {
    let faces = state
        .person_service
        .list_faces_for_media(media_id, user_id)
        .await?;
    let response = faces.into_iter().map(FaceRegionResponse::from).collect();
    Ok(Json(response))
}

async fn assign_face_to_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(face_id): Path<Uuid>,
    Json(payload): Json<AssignFaceRequest>,
) -> Result<Json<FaceRegionResponse>, ApiError> {
    let face = state
        .person_service
        .assign_face_to_person(face_id, payload.person_id, user_id)
        .await?;
    Ok(Json(FaceRegionResponse::from(face)))
}

async fn merge_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(target_person_id): Path<Uuid>,
    Json(payload): Json<MergePersonRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .person_service
        .merge_people(target_person_id, payload.source_person_id, user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn set_person_thumbnail(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
    Json(payload): Json<SetPersonThumbnailRequest>,
) -> Result<StatusCode, ApiError> {
    state
        .person_service
        .set_person_thumbnail(person_id, payload.face_region_id, user_id)
        .await?;
    Ok(StatusCode::OK)
}

async fn cluster_faces(
    State(state): State<AppState>,
    UserId(user_id): UserId,
) -> Result<StatusCode, ApiError> {
    state
        .person_service
        .cluster_unassigned_faces(user_id)
        .await?;
    Ok(StatusCode::OK)
}

async fn list_media_for_person(
    State(state): State<AppState>,
    UserId(user_id): UserId,
    Path(person_id): Path<Uuid>,
    ApiListMediaOptions(options): ApiListMediaOptions,
) -> Result<Json<PaginatedResponse<MediaResponse>>, ApiError> {
    let core_paginated_result = state
        .person_service
        .list_media_for_person(person_id, user_id, options)
        .await?;

    let api_response = map_paginated_response(core_paginated_result);
    Ok(Json(api_response))
}
