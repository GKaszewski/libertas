use std::sync::Arc;

use futures_util::StreamExt;
use libertas_core::plugins::PluginContext;
use libertas_infra::factory::{
    build_album_repository, build_database_pool, build_media_repository, build_user_repository,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{config::load_config, plugin_manager::PluginManager};

pub mod config;
pub mod plugin_manager;
pub mod plugins;

#[derive(Deserialize)]
struct MediaJob {
    media_id: Uuid,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting libertas worker...");

    let config = load_config()?;

    let db_pool = build_database_pool(&config.database).await?;
    println!("Worker connected to database.");

    let media_repo = build_media_repository(&config.database, db_pool.clone()).await?;
    let album_repo = build_album_repository(&config.database, db_pool.clone()).await?;
    let user_repo = build_user_repository(&config.database, db_pool.clone()).await?;

    let context = Arc::new(PluginContext {
        media_repo,
        album_repo,
        user_repo,
        media_library_path: config.media_library_path.clone(),
    });
    println!("Plugin context created.");

    let plugin_manager = Arc::new(PluginManager::new());

    let nats_client = async_nats::connect(&config.broker_url).await?;

    println!("Connected to NATS server at {}", config.broker_url);

    let mut subscriber = nats_client
        .queue_subscribe("media.new", "media_processors".to_string())
        .await?;
    println!("Subscribed to 'media.new' queue");

    while let Some(msg) = subscriber.next().await {
        let context = context.clone();
        let manager = plugin_manager.clone();
        tokio::spawn(async move {
            if let Err(e) = process_job(msg, context, manager).await {
                eprintln!("Job failed: {}", e);
            }
        });
    }

    Ok(())
}

async fn process_job(
    msg: async_nats::Message,
    context: Arc<PluginContext>,
    plugin_manager: Arc<PluginManager>,
) -> anyhow::Result<()> {
    let job: MediaJob = serde_json::from_slice(&msg.payload)?;

    let media = context
        .media_repo
        .find_by_id(job.media_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Media not found: {}", job.media_id))?;

    println!("Processing media: {}", media.original_filename);

    plugin_manager.process_media(&media, &context).await;

    println!("Successfully processed job for media_id: {}", media.id);

    Ok(())
}
