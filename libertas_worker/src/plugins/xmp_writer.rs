use std::path::PathBuf;

use async_trait::async_trait;
use libertas_core::{
    error::{CoreError, CoreResult},
    media_utils::is_invalid_exif_tag,
    models::{FaceRegion, Media, MediaMetadataSource, Tag},
    plugins::{MediaProcessorPlugin, PluginContext, PluginData},
};
use tokio::fs;
use xmp_toolkit::{
    XmpMeta, XmpValue,
    xmp_ns::{DC, EXIF, XMP},
};

pub struct XmpWriterPlugin;

#[async_trait]
impl MediaProcessorPlugin for XmpWriterPlugin {
    fn name(&self) -> &'static str {
        "xmp_writer"
    }

    async fn process(&self, media: &Media, context: &PluginContext) -> CoreResult<PluginData> {
        let metadata = context.metadata_repo.find_by_media_id(media.id).await?;
        let tags: Vec<Tag> = context.tag_repo.list_tags_for_media(media.id).await?;
        let faces: Vec<FaceRegion> = context.face_region_repo.find_by_media_id(media.id).await?;

        let file_path = PathBuf::from(&context.media_library_path).join(&media.storage_path);
        let xmp_path = format!("{}.xmp", file_path.to_string_lossy());

        let mut xmp = XmpMeta::new()
            .map_err(|e| CoreError::Unknown(format!("Failed to create new XMP metadata: {}", e)))?;

        XmpMeta::register_namespace(DC, "dc")
            .map_err(|e| CoreError::Unknown(format!("Failed to register DC namespace: {}", e)))?;
        XmpMeta::register_namespace(EXIF, "exif")
            .map_err(|e| CoreError::Unknown(format!("Failed to register EXIF namespace: {}", e)))?;
        XmpMeta::register_namespace(XMP, "xmp")
            .map_err(|e| CoreError::Unknown(format!("Failed to register XMP namespace: {}", e)))?;

        set_xmp_prop(&mut xmp, DC, "title", &media.original_filename)?;

        for meta in metadata {
            match meta.source {
                MediaMetadataSource::Exif => {
                    if is_invalid_exif_tag(&meta.tag_name, &meta.tag_value) {
                        continue;
                    }

                    set_xmp_prop(&mut xmp, EXIF, &meta.tag_name, &meta.tag_value)?;
                }
                MediaMetadataSource::TrackInfo => {
                    set_xmp_prop(&mut xmp, XMP, &meta.tag_name, &meta.tag_value)?;
                }
            }
        }

        if !tags.is_empty() {
            xmp.set_property(DC, "subject", &XmpValue::from("[]"))
                .map_err(|e| {
                    CoreError::Unknown(format!("Failed to create subject array in XMP: {}", e))
                })?;

            for tag in tags {
                add_xmp_array_item(&mut xmp, DC, "subject", &tag.name)?;
            }
        }

        write_face_regions(&mut xmp, &faces, context).await?;

        let xmp_str = xmp.to_string();

        fs::write(&xmp_path, xmp_str).await?;

        Ok(PluginData {
            message: "XMP sidecar written successfully.".to_string(),
        })
    }
}

fn set_xmp_prop(xmp: &mut XmpMeta, ns: &str, key: &str, value: &str) -> CoreResult<()> {
    xmp.set_property(ns, key, &XmpValue::from(value))
        .map_err(|e| CoreError::Unknown(format!("Failed to set {}:{} in XMP: {}", ns, key, e)))?;
    Ok(())
}

fn add_xmp_array_item(xmp: &mut XmpMeta, ns: &str, key: &str, value: &str) -> CoreResult<()> {
    xmp.append_array_item(ns, &XmpValue::from(key), &XmpValue::from(value))
        .map_err(|e| {
            CoreError::Unknown(format!(
                "Failed to append item to {}:{} array in XMP: {}",
                ns, key, e
            ))
        })?;
    Ok(())
}

async fn write_face_regions(
    xmp: &mut XmpMeta,
    faces: &[FaceRegion],
    context: &PluginContext,
) -> CoreResult<()> {
    if faces.is_empty() {
        return Ok(());
    }

    XmpMeta::register_namespace("", "mwg-rs")
        .map_err(|e| CoreError::Unknown(format!("Failed to register MWG namespace: {}", e)))?;

    xmp.set_property("", "mwg-rs:Regions", &XmpValue::from("[]"))
        .map_err(|e| CoreError::Unknown(format!("Failed to create Regions array in XMP: {}", e)))?;

    for face in faces {
        let mut person_name = "Unknown".to_string();
        if let Some(person_id) = face.person_id {
            if let Ok(Some(person)) = context.person_repo.find_by_id(person_id).await {
                person_name = person.name;
            }
        }

        let region_path = format!("Regions[last()]/mwg-rs:RegionInfo/{{ {} }}", face.id);
        xmp.set_property("mwg-rs", &region_path, &XmpValue::from("[]"))
            .map_err(|e| {
                CoreError::Unknown(format!("Failed to create RegionInfo in XMP: {}", e))
            })?;

        let name_path = format!("{}/mwg-rs:Name", region_path);
        set_xmp_prop(xmp, "mwg-rs", &name_path, &person_name)?;

        let area_str = format!(
            "{}, {}, {}, {}",
            face.x_min,
            face.y_min,
            face.x_max - face.x_min, // Width
            face.y_max - face.y_min  // Height
        );
        let area_path = format!("{}/mwg-rs:Area", region_path);
        set_xmp_prop(xmp, "mwg-rs", &area_path, &area_str)?;

        let type_path = format!("{}/mwg-rs:Type", region_path);
        set_xmp_prop(xmp, "mwg-rs", &type_path, "Face")?;
    }

    Ok(())
}
