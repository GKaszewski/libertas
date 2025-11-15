use std::sync::Arc;

use libertas_core::{
    ai::FaceDetector,
    config::{AiConfig, AppConfig, FaceDetectorRuntime},
    error::{CoreError, CoreResult},
    models::Media,
    plugins::{MediaProcessorPlugin, PluginContext},
};
use libertas_infra::ai::{
    remote_detector::RemoteNatsFaceDetector, tract_detector::TractFaceDetector,
};

use crate::plugins::{
    exif_reader::ExifReaderPlugin, face_detector::FaceDetectionPlugin, thumbnail::ThumbnailPlugin,
    xmp_writer::XmpWriterPlugin,
};

pub struct PluginManager {
    plugins: Vec<Arc<dyn MediaProcessorPlugin>>,
}

impl PluginManager {
    pub fn new(nats_client: async_nats::Client, config: AppConfig) -> Self {
        let mut plugins: Vec<Arc<dyn MediaProcessorPlugin>> = Vec::new();

        if let Some(ai_config) = &config.ai_config {
            match build_face_detector(ai_config, nats_client) {
                Ok(detector) => {
                    plugins.push(Arc::new(FaceDetectionPlugin::new(detector)));
                    println!("FaceDetectionPlugin loaded.");
                }
                Err(e) => {
                    eprintln!("Failed to load FaceDetectionPlugin: {}", e);
                }
            }
        }

        plugins.push(Arc::new(ExifReaderPlugin));
        plugins.push(Arc::new(ThumbnailPlugin));
        plugins.push(Arc::new(XmpWriterPlugin));

        println!("PluginManager loaded {} plugins", plugins.len());
        Self { plugins }
    }

    pub async fn process_media(&self, media: &Media, context: &Arc<PluginContext>) {
        println!(
            "PluginManager processing media: {}",
            media.original_filename
        );
        for plugin in &self.plugins {
            println!("Running plugin: {}", plugin.name());
            match plugin.process(media, context).await {
                Ok(data) => println!("Plugin {} succeeded: {}", plugin.name(), data.message),
                Err(e) => eprintln!("Plugin {} failed: {}", plugin.name(), e),
            }
        }
        println!("PluginManager finished processing media: {}", media.id);
    }
}

fn build_face_detector(
    config: &AiConfig,
    nats_client: async_nats::Client,
) -> CoreResult<Box<dyn FaceDetector>> {
    match &config.face_detector_runtime {
        FaceDetectorRuntime::Tract => {
            let model_path =
                config
                    .face_detector_model_path
                    .as_deref()
                    .ok_or(CoreError::Config(
                        "Tract runtime needs 'face_detector_model_path'".to_string(),
                    ))?;
            Ok(Box::new(TractFaceDetector::new(model_path)?))
        }

        FaceDetectorRuntime::Onnx => {
            unimplemented!("ONNX face detector not implemented yet");
        }

        FaceDetectorRuntime::RemoteNats { subject } => Ok(Box::new(RemoteNatsFaceDetector::new(
            nats_client.clone(),
            subject,
        ))),
    }
}
