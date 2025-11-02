use std::net::SocketAddr;

pub mod config;
pub mod error;
pub mod factory;
pub mod handlers;
pub mod middleware;
pub mod repositories;
pub mod routes;
pub mod security;
pub mod services;
pub mod state;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::load_config()?;
    let addr: SocketAddr = config.server_address.parse()?;

    let app_state = factory::build_app_state(config).await?;

    let app = routes::api_routes().with_state(app_state);

    println!("Starting server at http://{}", addr);

    let listner = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listner, app.into_make_service()).await?;

    Ok(())
}
