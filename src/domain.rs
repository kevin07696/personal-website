use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PublishStatus {
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Project {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub link: String,
    pub image_url: Option<String>,
    #[serde(flatten)]
    pub status: PublishStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BlogPost {
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub content: String,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
    #[serde(flatten)]
    pub status: PublishStatus,
}

#[derive(Deserialize, Debug, Clone)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
    #[serde(flatten)]
    pub status: PublishStatus,
}
