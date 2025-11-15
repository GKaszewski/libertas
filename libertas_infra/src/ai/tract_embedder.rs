use async_trait::async_trait;
use image::imageops;
use libertas_core::{
    ai::FaceEmbedder,
    error::{CoreError, CoreResult},
};
use std::sync::Arc;
use tokio::task;

use tract_onnx::{prelude::*, tract_core::ndarray::Array4};

type TractModel = SimplePlan<TypedFact, Box<dyn TypedOp>, Graph<TypedFact, Box<dyn TypedOp>>>;

pub struct TractFaceEmbedder {
    model: Arc<TractModel>,
}

impl TractFaceEmbedder {
    pub fn new(model_path: &str) -> CoreResult<Self> {
        let model = tract_onnx::onnx()
            .model_for_path(model_path)
            .map_err(|e| CoreError::Config(format!("Failed to load embedding model: {}", e)))?
            .with_input_fact(0, f32::fact([1, 112, 112, 3]).into())
            .map_err(|e| CoreError::Config(format!("Failed to set input fact: {}", e)))?
            .into_optimized()
            .map_err(|e| CoreError::Config(format!("Failed to optimize model: {}", e)))?
            .into_runnable()
            .map_err(|e| CoreError::Config(format!("Failed to make model runnable: {}", e)))?;

        Ok(Self {
            model: Arc::new(model),
        })
    }
}

#[async_trait]
impl FaceEmbedder for TractFaceEmbedder {
    async fn generate_embedding(&self, image_bytes: &[u8]) -> CoreResult<Vec<f32>> {
        let start_time = std::time::Instant::now();

        let image_bytes = image_bytes.to_vec();
        let model = self.model.clone();

        let embedding = task::spawn_blocking(move || {
            println!("Running face embedding locally on the CPU...");

            let img = image::load_from_memory(&image_bytes)
                .map_err(|e| CoreError::Unknown(format!("Failed to load cropped face: {}", e)))?;

            let resized = imageops::resize(&img, 112, 112, imageops::FilterType::Triangle);

            let tensor: Tensor = Array4::from_shape_fn((1, 112, 112, 3), |(_, y, x, c)| {
                (resized.get_pixel(x as u32, y as u32)[c] as f32 - 127.5) / 128.0
            })
            .into();

            let result = model
                .run(tvec!(tensor.into()))
                .map_err(|e| CoreError::Unknown(format!("Failed to run embedding model: {}", e)))?;

            let output_tensor = result[0].to_array_view::<f32>().map_err(|e| {
                CoreError::Unknown(format!("Failed to convert output tensor: {}", e))
            })?;

            let output_vec: Vec<f32> = output_tensor.as_slice().unwrap_or(&[]).to_vec();

            if output_vec.is_empty() {
                return Err(CoreError::Unknown(
                    "Embedding model returned empty output".to_string(),
                ));
            }

            let norm = (output_vec.iter().map(|&x| x * x).sum::<f32>()).sqrt();
            if norm > 1e-5 {
                let normalized_vec: Vec<f32> = output_vec.iter().map(|&x| x / norm).collect();
                Ok(normalized_vec)
            } else {
                Ok(output_vec)
            }
        })
        .await
        .map_err(|e| CoreError::Unknown(format!("Embedding task failed: {}", e)))?;

        let duration = start_time.elapsed();
        println!("Face embedding generated in {} ms", duration.as_millis());

        embedding
    }
}
