use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PublishStatus {
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl PublishStatus {
    /// The date a post is sorted and dated by: its published date, falling
    /// back to its created date when it has never been published. Used both
    /// for ordering lists newest-first and for the displayed published date,
    /// so the order a post sorts in matches the date it shows.
    pub fn effective_date(&self) -> DateTime<Utc> {
        self.published_at.unwrap_or(self.created_at)
    }

    /// The month a post came out, e.g. "May 2026", for short lists.
    pub fn month(&self) -> String {
        self.effective_date().format("%B %Y").to_string()
    }

    /// Reader-facing dates for a post: the published date (falling back to
    /// the created date for drafts), and an optional "updated" date shown
    /// only when the post was edited on a later calendar day than it was
    /// published. Formatted as a calendar date, e.g. "May 24, 2026".
    pub fn display_dates(&self) -> (String, Option<String>) {
        let published = self.effective_date();
        let updated = self
            .updated_at
            .filter(|u| u.date_naive() > published.date_naive());
        (
            published.format("%B %-d, %Y").to_string(),
            updated.map(|u| u.format("%B %-d, %Y").to_string()),
        )
    }
}

/// A short demo clip. `name` is the file stem in `static/videos/`, written by
/// `scripts/encode-video.sh`. Width and height reserve space on the page so
/// nothing jumps when the video loads.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Video {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub caption: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Project {
    pub slug: String,
    pub title: String,
    /// A shorter name for the side list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
    /// One line for the project cards. The description is used without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub description: String,
    #[serde(default, skip)]
    pub content: String,
    pub link: String,
    pub image_url: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub demo: Option<String>,
    #[serde(default)]
    pub video: Option<Video>,
    #[serde(flatten)]
    pub status: PublishStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BlogPost {
    pub slug: String,
    pub title: String,
    /// A shorter name for the side list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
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
    /// A shorter name for the side list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(y: i32, m: u32, d: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, 12, 0, 0).unwrap()
    }

    fn status(
        created: DateTime<Utc>,
        published: Option<DateTime<Utc>>,
        updated: Option<DateTime<Utc>>,
    ) -> PublishStatus {
        PublishStatus {
            is_published: published.is_some(),
            published_at: published,
            updated_at: updated,
            created_at: created,
        }
    }

    #[test]
    fn effective_date_prefers_published_at_then_falls_back_to_created() {
        let with_pub = status(at(2026, 1, 1), Some(at(2026, 5, 4)), None);
        assert_eq!(with_pub.effective_date(), at(2026, 5, 4));

        let draft = status(at(2026, 1, 1), None, None);
        assert_eq!(draft.effective_date(), at(2026, 1, 1));
    }

    #[test]
    fn published_date_prefers_published_at_then_falls_back_to_created() {
        let with_pub = status(at(2026, 1, 1), Some(at(2026, 5, 4)), None);
        assert_eq!(with_pub.display_dates().0, "May 4, 2026");

        let draft = status(at(2026, 1, 1), None, None);
        assert_eq!(draft.display_dates().0, "January 1, 2026");
    }

    #[test]
    fn updated_shows_only_when_a_later_calendar_day() {
        // Updated on a later day → shown.
        let later = status(at(2026, 1, 1), Some(at(2026, 5, 4)), Some(at(2026, 5, 24)));
        assert_eq!(later.display_dates().1, Some("May 24, 2026".to_string()));

        // Updated same calendar day as published → not shown.
        let same_day = status(at(2026, 1, 1), Some(at(2026, 5, 4)), Some(at(2026, 5, 4)));
        assert_eq!(same_day.display_dates().1, None);

        // No updated_at at all → not shown.
        let none = status(at(2026, 1, 1), Some(at(2026, 5, 4)), None);
        assert_eq!(none.display_dates().1, None);
    }
}
