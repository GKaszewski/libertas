use axum::{Json, Router, extract::State};

use crate::{error::ApiError, middleware::auth::UserId, schema::UserResponse, state::AppState};

pub async fn get_me(
    State(state): State<AppState>,
    UserId(user_id): UserId,
) -> Result<Json<UserResponse>, ApiError> {
    let user = state.user_service.get_user_details(user_id).await?;

    let response = UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
        storage_used: user.storage_used,
        storage_quota: user.storage_quota,
    };
    Ok(Json(response))
}

pub fn user_routes() -> Router<AppState> {
    Router::new().route("/me", axum::routing::get(get_me))
}
