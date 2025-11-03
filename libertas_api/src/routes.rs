use axum::{Router, routing::get};

use crate::{
    handlers::{album_handlers, auth_handlers, media_handlers, user_handlers},
    state::AppState,
};

pub fn api_routes(max_upload_size: usize) -> Router<AppState> {
    let auth_routes = auth_handlers::auth_routes();
    let user_routes = user_handlers::user_routes();
    let media_routes = media_handlers::media_routes(max_upload_size);
    let album_routes = album_handlers::album_routes();

    Router::new()
        .route("/api/v1/health", get(|| async { "OK" }))
        .nest("/api/v1/auth", auth_routes)
        .nest("/api/v1/users", user_routes)
        .nest("/api/v1/media", media_routes)
        .nest("/api/v1/albums", album_routes)
}
