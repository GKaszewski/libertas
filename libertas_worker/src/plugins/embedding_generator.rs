use std::{io::Cursor, path::PathBuf};

use async_trait::async_trait;
use image::{ImageFormat, ImageReader};
use libertas_core::{
    ai::FaceEmbedder,
    error::{CoreError, CoreResult},
    models::{FaceEmbedding, Media},
    plugins::{MediaProcessorPlugin, PluginContext, PluginData},
};
use tokio::fs;

pub struct EmbeddingGeneratorPlugin {
    embedder: Box<dyn FaceEmbedder>,
    model_id: i16,
}

impl EmbeddingGeneratorPlugin {
    pub fn new(embedder: Box<dyn FaceEmbedder>) -> Self {
        Self {
            embedder,
            model_id: 1, // todo: come from config or something
        }
    }

    fn f32_vec_to_bytes(vec: &[f32]) -> Vec<u8> {
        vec.iter().flat_map(|&f| f.to_le_bytes()).collect()
    }
}

#[async_trait]
impl MediaProcessorPlugin for EmbeddingGeneratorPlugin {
    fn name(&self) -> &'static str {
        "embedding_generator"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        if !media.mime_type.starts_with("image/") {
            return Ok(PluginData {
                message: "Not an image, skipping.".to_string(),
            });
        }

        // 1. Get all face regions for this media
        let faces = context.face_region_repo.find_by_media_id(media.id).await?;
        if faces.is_empty() {
            return Ok(PluginData {
                message: "No faces found to embed.".to_string(),
            });
        }

        // 2. Load the full original image
        let file_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);
        let image_bytes = fs::read(file_path).await?;
        let img = ImageReader::new(Cursor::new(&image_bytes))
            .with_guessed_format()?
            .decode()
            .map_err(|e| CoreError::Unknown(format!("Failed to decode image: {}", e)))?;

        let mut new_embeddings = 0;

        for face in faces {
            // 3. Check if embedding already exists
            if context
                .face_embedding_repo
                .find_by_face_region_id(face.id)
                .await?
                .is_some()
            {
                continue;
            }

            // 4. Crop the face from the main image
            let cropped_face = img.crop_imm(
                face.x_min as u32,
                face.y_min as u32,
                (face.x_max - face.x_min) as u32,
                (face.y_max - face.y_min) as u32,
            );

            // 5. Convert cropped image back to bytes (as JPEG)
            let mut buf = Cursor::new(Vec::new());
            cropped_face
                .write_to(&mut buf, ImageFormat::Jpeg)
                .map_err(|e| {
                    CoreError::Unknown(format!("Failed to encode cropped image: {}", e))
                })?;
            let cropped_bytes = buf.into_inner();

            // 6. Generate the embedding
            let embedding_f32 = self.embedder.generate_embedding(&cropped_bytes).await?;
            let embedding_bytes = Self::f32_vec_to_bytes(&embedding_f32);

            // 7. Save to database
            let embedding_model = FaceEmbedding {
                id: uuid::Uuid::new_v4(),
                face_region_id: face.id,
                model_id: self.model_id,
                embedding: embedding_bytes,
            };

            context.face_embedding_repo.create(&embedding_model).await?;
            new_embeddings += 1;
        }

        Ok(PluginData {
            message: format!("Generated {} new embeddings.", new_embeddings),
        })
    }
}
