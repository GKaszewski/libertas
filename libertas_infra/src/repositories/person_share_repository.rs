use async_trait::async_trait;
use libertas_core::{
    error::{CoreError, CoreResult},
    models::{Person, PersonPermission},
    repositories::PersonShareRepository,
};
use sqlx::{types::Uuid, PgPool};

use crate::db_models::{PostgresPersonPermission, PostgresPersonShared};

#[derive(Clone)]
pub struct PostgresPersonShareRepository {
    pool: PgPool,
}

impl PostgresPersonShareRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PersonShareRepository for PostgresPersonShareRepository {
    async fn create_or_update_share(
        &self,
        person_id: Uuid,
        user_id: Uuid,
        permission: PersonPermission,
    ) -> CoreResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO person_shares (person_id, user_id, permission)
            VALUES ($1, $2, $3)
            ON CONFLICT (person_id, user_id)
            DO UPDATE SET permission = $3
            "#,
            person_id,
            user_id,
            PostgresPersonPermission::from(permission) as PostgresPersonPermission,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(())
    }

    async fn remove_share(&self, person_id: Uuid, user_id: Uuid) -> CoreResult<()> {
        sqlx::query!(
            r#"
            DELETE FROM person_shares
            WHERE person_id = $1 AND user_id = $2
            "#,
            person_id,
            user_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(())
    }

    async fn get_user_permission(
        &self,
        person_id: Uuid,
        user_id: Uuid,
    ) -> CoreResult<Option<PersonPermission>> {
        let row = sqlx::query!(
            r#"
            SELECT permission as "permission: PostgresPersonPermission"
            FROM person_shares
            WHERE person_id = $1 AND user_id = $2
            "#,
            person_id,
            user_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(row.map(|r| r.permission.into()))
    }

    async fn list_people_shared_with_user(
        &self,
        user_id: Uuid,
    ) -> CoreResult<Vec<(Person, PersonPermission)>> {
        let shared_people = sqlx::query_as!(
            PostgresPersonShared,
            r#"
            SELECT p.id, p.owner_id, p.name, ps.permission as "permission: PostgresPersonPermission"
            FROM people p
            JOIN person_shares ps ON p.id = ps.person_id
            WHERE ps.user_id = $1
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::Database(e.to_string()))?;

        Ok(shared_people
            .into_iter()
            .map(PostgresPersonShared::into)
            .collect())
    }
}