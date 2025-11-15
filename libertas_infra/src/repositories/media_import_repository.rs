use async_trait::async_trait;
use libertas_core::{
    error::{CoreError, CoreResult},
    repositories::MediaImportRepository,
    schema::MediaImportBundle,
};
use sqlx::PgPool;

use crate::repositories::{
    media_metadata_repository::PostgresMediaMetadataRepository,
    media_repository::PostgresMediaRepository, user_repository::PostgresUserRepository,
};

#[derive(Clone)]
pub struct PostgresMediaImportRepository {
    pool: PgPool,
}

impl PostgresMediaImportRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MediaImportRepository for PostgresMediaImportRepository {
    async fn create_media_bundle(&self, bundle: MediaImportBundle) -> CoreResult<()> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| CoreError::Database(e.to_string()))?;

        PostgresMediaRepository::create_internal(&mut *tx, &bundle.media_model).await?;

        if !bundle.metadata_models.is_empty() {
            PostgresMediaMetadataRepository::create_batch_internal(
                &mut *tx,
                &bundle.metadata_models,
            )
            .await?;
        }

        PostgresUserRepository::update_storage_used_internal(
            &mut *tx,
            bundle.media_model.owner_id,
            bundle.file_size as i64,
        )
        .await?;

        tx.commit()
            .await
            .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(())
    }
}
