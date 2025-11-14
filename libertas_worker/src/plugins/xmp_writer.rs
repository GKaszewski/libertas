use std::path::PathBuf;

use async_trait::async_trait;
use libertas_core::{
    error::{CoreError, CoreResult},
    models::Media,
    plugins::{MediaProcessorPlugin, PluginContext, PluginData},
};
use tokio::fs;
use xmp_toolkit::{XmpMeta, XmpValue};

pub struct XmpWriterPlugin;

#[async_trait]
impl MediaProcessorPlugin for XmpWriterPlugin {
    fn name(&self) -> &'static str {
        "xmp_writer"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        let metadata = context.metadata_repo.find_by_media_id(media.id).await?;
        let file_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);
        let xmp_path = format!("{}.xmp", file_path.to_string_lossy());

        let mut xmp = XmpMeta::new()
            .map_err(|e| CoreError::Unknown(format!("Failed to create new XMP metadata: {}", e)))?;

        xmp.set_property(
            "http://purl.org/dc/elements/1.1/",
            "description",
            &XmpValue::from(media.original_filename.as_str()),
        )
        .map_err(|e| {
            CoreError::Unknown(format!("Failed to set description property in XMP: {}", e))
        })?;

        if let Some(date_tag) = metadata.iter().find(|m| m.tag_name == "DateTimeOriginal") {
            let date_str = &date_tag.tag_value;
            xmp.set_property(
                "http://ns.adobe.com/exif/1.0/",
                "DateTimeOriginal",
                &XmpValue::from(date_str.as_str()),
            )
            .map_err(|e| {
                CoreError::Unknown(format!("Failed to set DateTimeOriginal in XMP: {}", e))
            })?;
        }

        let xmp_str = xmp.to_string();

        fs::write(&xmp_path, xmp_str).await?;

        Ok(PluginData {
            message: "XMP sidecar written successfully.".to_string(),
        })
    }
}
