use axum::{Json, Router, extract::State};
use libertas_core::schema::UserResponse;

use crate::{error::ApiError, middleware::auth::UserId, state::AppState};

pub async fn get_me(
    State(state): State<AppState>,
    UserId(user_id): UserId,
) -> Result<Json<UserResponse>, ApiError> {
    let user = state.user_service.get_user_details(user_id).await?;

    let response = UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
    };
    Ok(Json(response))
}

pub fn user_routes() -> Router<AppState> {
    Router::new().route("/me", axum::routing::get(get_me))
}
