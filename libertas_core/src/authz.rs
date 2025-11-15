use uuid::Uuid;

use crate::models::{Album, AlbumPermission, Media, Person, PersonPermission, Role, User};

pub enum Permission {
    // Media
    ViewMedia(Uuid),
    EditMedia(Uuid),
    AddTags(Uuid),
    RemoveTags(Uuid),
    EditTags(Uuid),
    DeleteMedia(Uuid),

    // Albums
    ViewAlbum(Uuid),
    AddToAlbum(Uuid),
    EditAlbum(Uuid),
    ShareAlbum(Uuid),
    DeleteAlbum(Uuid),

    // People
    ViewPerson(Uuid),
    EditPerson(Uuid),
    UsePerson(Uuid),
    SharePerson(Uuid),
    DeletePerson(Uuid),

    // Faces
    ViewFaces(Uuid),
    AssignFace(Uuid),
}

pub trait Ownable {
    fn owner_id(&self) -> Uuid;
}

impl Ownable for Media {
    fn owner_id(&self) -> Uuid {
        self.owner_id
    }
}

impl Ownable for Album {
    fn owner_id(&self) -> Uuid {
        self.owner_id
    }
}

impl Ownable for Person {
    fn owner_id(&self) -> Uuid {
        self.owner_id
    }
}

pub fn is_admin(user: &User) -> bool {
    user.role == Role::Admin
}

pub fn is_owner(user_id: Uuid, entity: &impl Ownable) -> bool {
    user_id == entity.owner_id()
}

pub fn can_view_album(
    user_id: Uuid,
    album: &Album,
    share_permission: Option<AlbumPermission>,
) -> bool {
    is_owner(user_id, album) || share_permission.is_some()
}

pub fn can_contribute_to_album(
    user_id: Uuid,
    album: &Album,
    share_permission: Option<AlbumPermission>,
) -> bool {
    is_owner(user_id, album) || share_permission == Some(AlbumPermission::Contribute)
}

pub fn can_access_person(
    user_id: Uuid,
    person: &Person,
    share_permission: Option<PersonPermission>,
) -> bool {
    is_owner(user_id, person) || share_permission.is_some()
}

pub fn can_use_person(
    user_id: Uuid,
    person: &Person,
    share_permission: Option<PersonPermission>,
) -> bool {
    is_owner(user_id, person) || share_permission == Some(PersonPermission::CanUse)
}
