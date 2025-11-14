use async_trait::async_trait;
use std::path::PathBuf;

use libertas_core::{
    error::CoreResult, media_utils::extract_exif_data, models::Media, plugins::{MediaProcessorPlugin, PluginContext, PluginData}
};

pub struct ExifReaderPlugin;

#[async_trait]
impl MediaProcessorPlugin for ExifReaderPlugin {
    fn name(&self) -> &'static str {
        "exif_reader"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        let file_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);

        let (width, height, location, date_taken) = match extract_exif_data(&file_path).await {
            Ok(data) => (data.width, data.height, data.location, data.date_taken),
            Err(e) => {
                return Ok(PluginData {
                    message: format!("Could not parse EXIF: {}", e),
                });
            }
        };

        if width.is_some() || height.is_some() || location.is_some() || date_taken.is_some() {
            context
                .media_repo
                .update_exif_data(media.id, width, height, location.clone(), date_taken)
                .await?;

            let message = format!(
                "Extracted EXIF: width={:?}, height={:?}, location={:?}, date_taken={:?}",
                width, height, location, date_taken
            );
            Ok(PluginData { message })
        } else {
            Ok(PluginData {
                message: "No EXIF width/height or GPS location found.".to_string(),
            })
        }
    }
}