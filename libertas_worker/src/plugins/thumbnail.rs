use std::path::PathBuf;

use async_trait::async_trait;
use libertas_core::{config::ThumbnailFormat, error::{CoreError, CoreResult}, models::Media, plugins::{MediaProcessorPlugin, PluginContext, PluginData}};
use tokio::fs;

pub struct ThumbnailPlugin;

#[async_trait]
impl MediaProcessorPlugin for ThumbnailPlugin {
    fn name(&self) -> &'static str {
        "thumbnail_generator"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        let config = &context.config.thumbnail_config;

        println!("Thumbnail config: {:?}", config);

        if config.is_none() {
            return Ok(PluginData {
                message: "Thumbnail generation is disabled in config.".to_string(),
            });
        }

        let config = config.as_ref().unwrap();
        let original_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);

        let extension = match config.format {
            ThumbnailFormat::Jpeg => "jpg",
            ThumbnailFormat::Webp => "webp",
        };
        let thumbnail_filename = format!("{}_thumb.{}", media.id, extension);
        let thumbnail_path = PathBuf::from(&config.library_path).join(thumbnail_filename);

        if let Some(parent) = thumbnail_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).await?;
            }
        }

        if !media.mime_type.starts_with("image/") {
            return Ok(PluginData {
                message: "Media is not an image; skipping thumbnail generation.".to_string(),
            });
        }

        let img = image::open(&original_path)
        .map_err(|e| CoreError::Unknown(format!("Failed to open image: {}", e)))?;

        let thumb = img.thumbnail(config.width, config.height);

        match config.format {
            ThumbnailFormat::Jpeg => {
                thumb
                    .save_with_format(&thumbnail_path, image::ImageFormat::Jpeg)
            },
            ThumbnailFormat::Webp => {
                thumb
                    .save_with_format(&thumbnail_path, image::ImageFormat::WebP)
            },
        }.map_err(|e| CoreError::Unknown(format!("Failed to save thumbnail: {}", e)))?;

        let thumb_path_str = thumbnail_path.to_string_lossy().to_string();
        context
            .media_repo
            .update_thumbnail_path(media.id, thumb_path_str)
            .await?;

        Ok(PluginData {
            message: format!("Thumbnail generated at {:?}", thumbnail_path.display()),
        })
    }
}