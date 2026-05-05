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
    #[serde(default, skip)]
    pub content: String,
    pub link: String,
    pub image_url: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub demo: Option<String>,
    #[serde(flatten)]
    pub status: PublishStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BlogPost {
    pub slug: String,
    pub title: String,
    #[serde(default, skip)]
    pub content: String,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
    #[serde(flatten)]
    pub status: PublishStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
    #[serde(default)]
    pub preview: String,
    #[serde(flatten)]
    pub status: PublishStatus,
}

pub trait HasPublishStatus {
    fn status(&self) -> &PublishStatus;
    fn status_mut(&mut self) -> &mut PublishStatus;
}

impl HasPublishStatus for BlogPost {
    fn status(&self) -> &PublishStatus {
        &self.status
    }
    fn status_mut(&mut self) -> &mut PublishStatus {
        &mut self.status
    }
}

impl HasPublishStatus for Project {
    fn status(&self) -> &PublishStatus {
        &self.status
    }
    fn status_mut(&mut self) -> &mut PublishStatus {
        &mut self.status
    }
}

impl HasPublishStatus for PostSummary {
    fn status(&self) -> &PublishStatus {
        &self.status
    }
    fn status_mut(&mut self) -> &mut PublishStatus {
        &mut self.status
    }
}
