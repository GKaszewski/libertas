use async_trait::async_trait;
use libertas_core::{error::{CoreError, CoreResult}, models::Tag, repositories::TagRepository};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db_models::PostgresTag;

#[derive(Clone)]
pub struct PostgresTagRepository {
    pool: PgPool,
}

impl PostgresTagRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TagRepository for PostgresTagRepository {
    async fn find_or_create_tags(&self, tag_names: &[String]) -> CoreResult<Vec<Tag>> {
        if tag_names.is_empty() {
            return Ok(Vec::new());
        }

        let new_ids: Vec<Uuid> = (0..tag_names.len()).map(|_| Uuid::new_v4()).collect();

        sqlx::query!(
            r#"
            INSERT INTO tags (id, name)
            SELECT * FROM unnest($1::uuid[], $2::text[])
            ON CONFLICT (name) DO NOTHING
            "#,
            &new_ids,
            tag_names,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        let pg_tags = sqlx::query_as!(
            PostgresTag,
            r#"
            SELECT id, name
            FROM tags
            WHERE name = ANY($1)
            "#,
            tag_names
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(pg_tags.into_iter().map(Tag::from).collect())
    }

    async fn add_tags_to_media(&self, media_id: Uuid, tag_ids: &[Uuid]) -> CoreResult<()> {
        if tag_ids.is_empty() {
            return Ok(());
        }

        sqlx::query!(
            r#"
            INSERT INTO media_tags (media_id, tag_id)
            SELECT $1, tag_id FROM unnest($2::uuid[]) AS tag_id
            ON CONFLICT (media_id, tag_id) DO NOTHING
            "#,
            media_id,
            tag_ids
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(())
    }

    async fn remove_tags_from_media(&self, media_id: Uuid, tag_ids: &[Uuid]) -> CoreResult<()> {
        if tag_ids.is_empty() {
            return Ok(());
        }

        sqlx::query!(
            r#"
            DELETE FROM media_tags
            WHERE media_id = $1 AND tag_id = ANY($2)
            "#,
            media_id,
            tag_ids
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(())
    }

    async fn list_tags_for_media(&self, media_id: Uuid) -> CoreResult<Vec<Tag>> {
        let pg_tags = sqlx::query_as!(
            PostgresTag,
            r#"
            SELECT t.id, t.name
            FROM tags t
            JOIN media_tags mt ON t.id = mt.tag_id
            WHERE mt.media_id = $1
            "#,
            media_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(pg_tags.into_iter().map(Tag::from).collect())
    }

    async fn find_tag_by_name(&self, name: &str) -> CoreResult<Option<Tag>> {
        let pg_tag = sqlx::query_as!(
            PostgresTag,
            r#"
            SELECT id, name
            FROM tags
            WHERE name = $1
            "#,
            name
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(pg_tag.map(Tag::from))
    }
}