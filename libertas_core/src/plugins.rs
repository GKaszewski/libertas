use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    config::AppConfig,
    error::CoreResult,
    models::Media,
    repositories::{
        AlbumRepository, FaceEmbeddingRepository, FaceRegionRepository, MediaMetadataRepository,
        MediaRepository, PersonRepository, TagRepository, UserRepository,
    },
};

pub struct PluginData {
    pub message: String,
}

pub struct PluginContext {
    pub media_repo: Arc<dyn MediaRepository>,
    pub album_repo: Arc<dyn AlbumRepository>,
    pub user_repo: Arc<dyn UserRepository>,
    pub metadata_repo: Arc<dyn MediaMetadataRepository>,
    pub tag_repo: Arc<dyn TagRepository>,
    pub person_repo: Arc<dyn PersonRepository>,
    pub face_region_repo: Arc<dyn FaceRegionRepository>,
    pub face_embedding_repo: Arc<dyn FaceEmbeddingRepository>,
    pub media_library_path: String,
    pub config: Arc<AppConfig>,
}

#[async_trait]
pub trait MediaProcessorPlugin: Send + Sync {
    fn name(&self) -> &'static str;

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData>;
}
