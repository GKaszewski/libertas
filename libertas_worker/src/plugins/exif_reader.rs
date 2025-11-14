use async_trait::async_trait;
use uuid::Uuid;
use std::path::PathBuf;

use libertas_core::{
    error::CoreResult, media_utils::extract_exif_data, models::{Media, MediaMetadata}, plugins::{MediaProcessorPlugin, PluginContext, PluginData}
};

pub struct ExifReaderPlugin;

#[async_trait]
impl MediaProcessorPlugin for ExifReaderPlugin {
    fn name(&self) -> &'static str {
        "exif_reader"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        let file_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);

        let extracted_data = match extract_exif_data(&file_path).await {
            Ok(data) => data,
            Err(e) => {
                return Ok(PluginData {
                    message: format!("Could not parse EXIF: {}", e),
                });
            }
        };

        let mut metadata_models = Vec::new();
        for (source, tag_name, tag_value) in extracted_data.all_tags {
            metadata_models.push(MediaMetadata {
                id: Uuid::new_v4(),
                media_id: media.id,
                source,
                tag_name,
                tag_value,
            });
        }

        let message;
        if !metadata_models.is_empty() {
            context
                .metadata_repo
                .create_batch(&metadata_models)
                .await?;
            message = format!("Saved {} metadata tags.", metadata_models.len());
        } else {
            message = "No metadata tags found.".to_string();
        }

        Ok(PluginData { message })
    }
}