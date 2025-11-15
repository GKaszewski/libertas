use std::{
    io::Cursor,
    path::{Path, PathBuf},
};

use chrono::{DateTime, Datelike, NaiveDateTime, Utc};
use nom_exif::{AsyncMediaParser, AsyncMediaSource, ExifIter, MediaParser, MediaSource, TrackInfo};

use crate::{
    error::{CoreError, CoreResult},
    models::MediaMetadataSource,
};

#[derive(Default, Debug)]
pub struct ExtractedExif {
    pub all_tags: Vec<(MediaMetadataSource, String, String)>,
}

const EXIF_DATE_FORMATS: &[&str] = &[
    "%Y:%m:%d %H:%M:%S",
    "%Y-%m-%d %H:%M:%S",
    "%Y/%m/%d %H:%M:%S",
    "%Y-%m-%dT%H:%M:%S",
];

pub fn parse_exif_datetime(s: &str) -> Option<DateTime<Utc>> {
    for format in EXIF_DATE_FORMATS {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(s, format) {
            return Some(ndt.and_local_timezone(Utc).unwrap());
        }
    }
    None
}

pub fn extract_exif_data_from_bytes(bytes: &[u8]) -> CoreResult<ExtractedExif> {
    let ms = MediaSource::seekable(Cursor::new(bytes))
        .map_err(|e| CoreError::Unknown(format!("Failed to open bytes for EXIF: {}", e)))?;

    let mut parser = MediaParser::new();

    let all_tags = if ms.has_exif() {
        let iter: ExifIter = match parser.parse(ms) {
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
                            "!! EXIF parsing error for tag 0x{:04x}: {}",
                            x.tag_code(),
                            e
                        );
                        None
                    }
                }
            })
            .collect::<Vec<_>>()
    } else {
        match parser.parse::<_, _, TrackInfo>(ms) {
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

pub fn get_storage_path_and_date(
    extracted_data: &ExtractedExif,
    filename: &str,
) -> (PathBuf, Option<DateTime<Utc>>) {
    let date_taken_str = extracted_data
        .all_tags
        .iter()
        .find(|(source, tag_name, _)| {
            *source == MediaMetadataSource::Exif
                && (tag_name == "DateTimeOriginal" || tag_name == "ModifyDate")
        })
        .map(|(_, _, tag_value)| tag_value);

    let date_taken = date_taken_str.and_then(|s| parse_exif_datetime(s));
    let file_date = date_taken.clone().unwrap_or_else(chrono::Utc::now);

    let year = file_date.year().to_string();
    let month = format!("{:02}", file_date.month());

    let storage_path = PathBuf::from(&year).join(&month).join(filename);

    (storage_path, date_taken)
}

pub fn is_invalid_exif_tag(tag_name: &str, tag_value: &str) -> bool {
    if tag_name.starts_with("Unknown(") {
        return true;
    }

    if tag_value.starts_with("U16Array")
        || tag_value.starts_with("U32Array")
        || tag_value.starts_with("U8Array")
        || tag_value.starts_with("URationalArray")
        || tag_value.starts_with("Undefined")
    {
        return true;
    }

    false
}
