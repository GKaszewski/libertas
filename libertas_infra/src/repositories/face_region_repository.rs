use async_trait::async_trait;
use libertas_core::{
    error::{CoreError, CoreResult},
    models::FaceRegion,
    repositories::FaceRegionRepository,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db_models::PostgresFaceRegion;

#[derive(Clone)]
pub struct PostgresFaceRegionRepository {
    pool: PgPool,
}

impl PostgresFaceRegionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl FaceRegionRepository for PostgresFaceRegionRepository {
    async fn create_batch(&self, face_regions: &[FaceRegion]) -> CoreResult<()> {
        if face_regions.is_empty() {
            return Ok(());
        }

        let mut ids = Vec::with_capacity(face_regions.len());
        let mut media_ids = Vec::with_capacity(face_regions.len());
        let mut person_ids = Vec::with_capacity(face_regions.len());
        let mut x_mins = Vec::with_capacity(face_regions.len());
        let mut y_mins = Vec::with_capacity(face_regions.len());
        let mut x_maxs = Vec::with_capacity(face_regions.len());
        let mut y_maxs = Vec::with_capacity(face_regions.len());

        for fr in face_regions {
            ids.push(fr.id);
            media_ids.push(fr.media_id);
            person_ids.push(fr.person_id);
            x_mins.push(fr.x_min);
            y_mins.push(fr.y_min);
            x_maxs.push(fr.x_max);
            y_maxs.push(fr.y_max);
        }

        sqlx::query!(
            r#"
            INSERT INTO face_regions (id, media_id, person_id, x_min, y_min, x_max, y_max)
            SELECT * FROM unnest(
                $1::uuid[], $2::uuid[], $3::uuid[],
                $4::real[], $5::real[], $6::real[], $7::real[]
            )
            "#,
            &ids,
            &media_ids,
            &person_ids as &[Option<Uuid>],
            &x_mins,
            &y_mins,
            &x_maxs,
            &y_maxs
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(())
    }

    async fn find_by_media_id(&self, media_id: Uuid) -> CoreResult<Vec<FaceRegion>> {
        let pg_faces = sqlx::query_as!(
            PostgresFaceRegion,
            r#"
            SELECT id, media_id, person_id, x_min, y_min, x_max, y_max
            FROM face_regions
            WHERE media_id = $1
            "#,
            media_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(pg_faces.into_iter().map(FaceRegion::from).collect())
    }

    async fn find_by_id(&self, face_region_id: Uuid) -> CoreResult<Option<FaceRegion>> {
        let pg_face = sqlx::query_as!(
            PostgresFaceRegion,
            r#"
            SELECT id, media_id, person_id, x_min, y_min, x_max, y_max
            FROM face_regions
            WHERE id = $1
            "#,
            face_region_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(pg_face.map(FaceRegion::from))
    }

    async fn update_person_id(&self, face_region_id: Uuid, person_id: Uuid) -> CoreResult<()> {
        sqlx::query!(
            r#"
            UPDATE face_regions
            SET person_id = $1
            WHERE id = $2
            "#,
            person_id,
            face_region_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(())
    }

    async fn delete(&self, face_region_id: Uuid) -> CoreResult<()> {
        sqlx::query!(
            r#"
            DELETE FROM face_regions
            WHERE id = $1
            "#,
            face_region_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(())
    }

    async fn reassign_person(&self, old_person_id: Uuid, new_person_id: Uuid) -> CoreResult<()> {
        sqlx::query!(
            r#"
            UPDATE face_regions
            SET person_id = $1
            WHERE person_id = $2
            "#,
            new_person_id,
            old_person_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(())
    }
}
