use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub enum DatabaseType {
    Postgres,
    Sqlite,
}

#[derive(Deserialize, Clone)]
pub struct DatabaseConfig {
    pub db_type: DatabaseType,
    pub url: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ThumbnailFormat {
    Jpeg,
    Webp,
}

#[derive(Deserialize, Clone)]
pub struct ThumbnailConfig {
    pub format: ThumbnailFormat,
    pub quality: u8,
    pub width: u32,
    pub height: u32,
    pub library_path: String,
}

#[derive(Deserialize, Clone)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server_address: String,
    pub jwt_secret: String,
    pub media_library_path: String,
    pub broker_url: String,
    pub max_upload_size_mb: Option<u32>,
    pub default_storage_quota_gb: Option<u64>,
    pub allowed_sort_columns: Option<Vec<String>>,
    pub thumbnail_config: Option<ThumbnailConfig>,
}
