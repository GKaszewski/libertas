use std::sync::Arc;

use async_trait::async_trait;
use libertas_core::{
    authz::Permission,
    error::CoreResult,
    models::Tag,
    repositories::TagRepository,
    services::{AuthorizationService, TagService},
};
use uuid::Uuid;

pub struct TagServiceImpl {
    tag_repo: Arc<dyn TagRepository>,
    auth_service: Arc<dyn AuthorizationService>,
}

impl TagServiceImpl {
    pub fn new(
        tag_repo: Arc<dyn TagRepository>,
        auth_service: Arc<dyn AuthorizationService>,
    ) -> Self {
        Self {
            tag_repo,
            auth_service,
        }
    }
}

#[async_trait]
impl TagService for TagServiceImpl {
    async fn add_tags_to_media(
        &self,
        media_id: Uuid,
        tag_names: &[String],
        user_id: Uuid,
    ) -> CoreResult<Vec<Tag>> {
        self.auth_service
            .check_permission(Some(user_id), Permission::AddTags(media_id))
            .await?;

        let mut tag_ids = Vec::new();
        let tags = self.tag_repo.find_or_create_tags(tag_names).await?;
        for tag in &tags {
            tag_ids.push(tag.id);
        }

        self.tag_repo.add_tags_to_media(media_id, &tag_ids).await?;

        Ok(tags)
    }

    async fn remove_tags_from_media(
        &self,
        media_id: Uuid,
        tag_names: &[String],
        user_id: Uuid,
    ) -> CoreResult<()> {
        self.auth_service
            .check_permission(Some(user_id), Permission::RemoveTags(media_id))
            .await?;

        let tags = self.tag_repo.find_or_create_tags(tag_names).await?;
        let mut tag_ids = Vec::new();
        for tag in &tags {
            tag_ids.push(tag.id);
        }

        self.tag_repo
            .remove_tags_from_media(media_id, &tag_ids)
            .await?;

        Ok(())
    }

    async fn list_tags_for_media(&self, media_id: Uuid, user_id: Uuid) -> CoreResult<Vec<Tag>> {
        self.auth_service
            .check_permission(Some(user_id), Permission::ViewMedia(media_id))
            .await?;

        let tags = self.tag_repo.list_tags_for_media(media_id).await?;

        Ok(tags)
    }
}
