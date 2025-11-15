use std::sync::Arc;

use async_trait::async_trait;
use libertas_core::{authz, error::{CoreError, CoreResult}, models::{Media, Tag}, repositories::{MediaRepository, TagRepository}, services::TagService};
use uuid::Uuid;

pub struct TagServiceImpl {
    tag_repo: Arc<dyn TagRepository>,
    media_repo: Arc<dyn MediaRepository>,
}

impl TagServiceImpl {
    pub fn new(
        tag_repo: Arc<dyn TagRepository>,
        media_repo: Arc<dyn MediaRepository>,
    ) -> Self {
        Self {
            tag_repo,
            media_repo,
        }
    }

    async fn authorize_media_access(
        &self,
        media_id: Uuid,
        user_id: Uuid,
    ) -> CoreResult<Media> {
        let media = self.media_repo.find_by_id(media_id).await?.ok_or(CoreError::NotFound("Media".to_string(), media_id))?;

        if !authz::is_owner(user_id, &media) {
           return Err(CoreError::Auth(
                "User does not have permission to access this media".to_string(),
            ));
        }

        Ok(media)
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
        self.authorize_media_access(media_id, user_id).await?;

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
        self.authorize_media_access(media_id, user_id).await?;

        let tags = self.tag_repo.find_or_create_tags(tag_names).await?;
        let mut tag_ids = Vec::new();
        for tag in &tags {
            tag_ids.push(tag.id);
        }

        self.tag_repo.remove_tags_from_media(media_id, &tag_ids).await?;

        Ok(())
    }

    async fn list_tags_for_media(
        &self,
        media_id: Uuid,
        user_id: Uuid,
    ) -> CoreResult<Vec<Tag>> {
        self.authorize_media_access(media_id, user_id).await?;

        let tags = self.tag_repo.list_tags_for_media(media_id).await?;

        Ok(tags)
    }
}