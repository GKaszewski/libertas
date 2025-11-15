use std::path::PathBuf;

use async_trait::async_trait;
use libertas_core::{
    ai::FaceDetector,
    error::CoreResult,
    models::{FaceRegion, Media},
    plugins::{MediaProcessorPlugin, PluginContext, PluginData},
};
use tokio::fs;

pub struct FaceDetectionPlugin {
    detector: Box<dyn FaceDetector>,
}

impl FaceDetectionPlugin {
    pub fn new(detector: Box<dyn FaceDetector>) -> Self {
        Self { detector }
    }
}

#[async_trait]
impl MediaProcessorPlugin for FaceDetectionPlugin {
    fn name(&self) -> &'static str {
        "FaceDetectionPlugin"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        let start_time = std::time::Instant::now();

        if !media.mime_type.starts_with("image/") {
            return Ok(PluginData {
                message: "Not an image, skipping.".to_string(),
            });
        }

        let file_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);
        let image_bytes = fs::read(file_path).await?;

        let boxes = self.detector.detect_faces(&image_bytes).await?;

        if boxes.is_empty() {
            return Ok(PluginData {
                message: "No faces detected.".to_string(),
            });
        }

        let face_regions: Vec<FaceRegion> = boxes
            .into_iter()
            .map(|b| FaceRegion {
                id: uuid::Uuid::new_v4(),
                media_id: media.id,
                person_id: None,
                x_min: b.x_min,
                y_min: b.y_min,
                x_max: b.x_max,
                y_max: b.y_max,
            })
            .collect();

        context.face_region_repo.create_batch(&face_regions).await?;

        let duration = start_time.elapsed();
        println!("Face detection took: {:?}", duration);

        Ok(PluginData {
            message: format!(
                "Successfully detected and saved {} faces.",
                face_regions.len()
            ),
        })
    }
}
