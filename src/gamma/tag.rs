use chrono::{DateTime, Utc};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub label: String,
    pub slug: String,
    #[serde(default)]
    pub force_show: bool,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub created_by: Option<i64>,
    #[serde(default)]
    pub updated_by: Option<i64>,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub is_carousel: Option<bool>,
    #[serde(default)]
    pub force_hide: Option<bool>,
}
