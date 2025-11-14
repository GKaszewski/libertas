use std::path::Path;

use chrono::{DateTime, NaiveDateTime, Utc};
use nom_exif::{AsyncMediaParser, AsyncMediaSource, ExifIter, TrackInfo};

use crate::{error::{CoreError, CoreResult}, models::MediaMetadataSource};

#[derive(Default, Debug)]
pub struct ExtractedExif {
    pub all_tags: Vec<(MediaMetadataSource, String, String)>,
}

pub fn parse_exif_datetime(s: &str) -> Option<DateTime<Utc>> {
    NaiveDateTime::parse_from_str(s, "%Y:%m:%d %H:%M:%S")
        .ok()
        .map(|ndt| ndt.and_local_timezone(Utc).unwrap())
}

pub async fn extract_exif_data(file_path: &Path) -> CoreResult<ExtractedExif> {
   let ms = AsyncMediaSource::file_path(file_path)
        .await
        .map_err(|e| CoreError::Unknown(format!("Failed to open file for EXIF: {}", e)))?;

    let mut parser = AsyncMediaParser::new();

    let all_tags = if ms.has_exif() {
        let iter: ExifIter = match parser.parse(ms).await {
            Ok(iter) => iter,
            Err(e) => {
                println!("Could not parse EXIF: {}", e);
                return Ok(ExtractedExif::default());
            }
        };

        iter.into_iter()
            .filter_map(|mut x| {
                let res = x.take_result();
                match res {
                    Ok(v) => Some((
                        MediaMetadataSource::Exif,
                        x.tag()
                            .map(|t| t.to_string())
                            .unwrap_or_else(|| format!("Unknown(0x{:04x})", x.tag_code())),
                        v.to_string(),
                    )),
                    Err(e) => {
                        println!(
                            "   !! EXIF parsing error for tag 0x{:04x}: {}",
                            x.tag_code(),
                            e
                        );
                        None
                    }
                }
            })
            .collect::<Vec<_>>()
    } else {
        match parser.parse::<_, _, TrackInfo>(ms).await {
            Ok(info) => info
                .into_iter()
                .map(|x| {
                    (
                        MediaMetadataSource::TrackInfo,
                        x.0.to_string(),
                        x.1.to_string(),
                    )
                })
                .collect::<Vec<_>>(),
            Err(e) => {
                println!("Could not parse TrackInfo: {}", e);
                return Ok(ExtractedExif::default());
            }
        }
    };

    Ok(ExtractedExif { all_tags })
}