use async_trait::async_trait;
use libertas_core::{
    error::{CoreError, CoreResult},
    models::MediaMetadata,
    repositories::MediaMetadataRepository,
};
use sqlx::PgPool;

use crate::db_models::{PostgresMediaMetadata, PostgresMediaMetadataSource};

pub struct PostgresMediaMetadataRepository {
    pool: PgPool,
}

impl PostgresMediaMetadataRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub(crate) async fn create_batch_internal<'a>(
        exec: impl sqlx::Executor<'a, Database = sqlx::Postgres>,
        metadata: &[MediaMetadata],
    ) -> CoreResult<()> {
        if metadata.is_empty() {
            return Ok(());
        }

        let mut ids = Vec::with_capacity(metadata.len());
        let mut media_ids = Vec::with_capacity(metadata.len());
        let mut sources = Vec::with_capacity(metadata.len());
        let mut tag_names = Vec::with_capacity(metadata.len());
        let mut tag_values = Vec::with_capacity(metadata.len());

        for item in metadata {
            ids.push(item.id);
            media_ids.push(item.media_id);
            sources.push(item.source.into());
            tag_names.push(item.tag_name.clone());
            tag_values.push(item.tag_value.clone());
        }

        sqlx::query!(
            r#"
            INSERT INTO media_metadata (id, media_id, source, tag_name, tag_value)
            SELECT * FROM unnest(
            $1::uuid[],
            $2::uuid[],
            $3::text[],
            $4::text[],
            $5::text[]
            )
            "#,
            &ids,
            &media_ids,
            &sources as &[PostgresMediaMetadataSource],
            &tag_names,
            &tag_values,
        )
        .execute(exec)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(())
    }
}

#[async_trait]
impl MediaMetadataRepository for PostgresMediaMetadataRepository {
    async fn create_batch(&self, metadata: &[MediaMetadata]) -> CoreResult<()> {
        Self::create_batch_internal(&self.pool, metadata).await
    }

    async fn find_by_media_id(&self, media_id: uuid::Uuid) -> CoreResult<Vec<MediaMetadata>> {
        let pg_metadata = sqlx::query_as!(
            PostgresMediaMetadata,
            r#"
            SELECT id, media_id, source, tag_name, tag_value
            FROM media_metadata
            WHERE media_id = $1
            "#,
            media_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        let metadata = pg_metadata.into_iter().map(|m| m.into()).collect();
        Ok(metadata)
    }
}
