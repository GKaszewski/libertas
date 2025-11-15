use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::CoreResult;

#[derive(Debug, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x_min: f32,
    pub y_min: f32,
    pub x_max: f32,
    pub y_max: f32,
}

#[async_trait]
pub trait FaceDetector: Send + Sync {
    async fn detect_faces(&self, image_bytes: &[u8]) -> CoreResult<Vec<BoundingBox>>;
}

#[async_trait]
pub trait FaceEmbedder: Send + Sync {
    /// Generates a feature vector for a cropped face image.
    /// The image bytes should be a pre-cropped face.
    async fn generate_embedding(&self, image_bytes: &[u8]) -> CoreResult<Vec<f32>>;
}
