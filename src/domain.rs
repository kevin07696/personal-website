use jiff::tz::TimeZone;
use jiff::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PublishStatus {
    pub is_published: bool,
    pub published_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl PublishStatus {
    /// The date a post is sorted and dated by: its published date, falling
    /// back to its created date when it has never been published. Used both
    /// for ordering lists newest-first and for the displayed published date,
    /// so the order a post sorts in matches the date it shows.
    pub fn effective_date(&self) -> Timestamp {
        self.published_at.unwrap_or(self.created_at)
    }

    /// The month a post came out, e.g. "May 2026", for short lists.
    pub fn month(&self) -> String {
        self.effective_date().strftime("%B %Y").to_string()
    }

    /// Reader-facing dates for a post: the published date (falling back to
    /// the created date for drafts), and an optional "updated" date shown
    /// only when the post was edited on a later calendar day than it was
    /// published. Formatted as a calendar date, e.g. "May 24, 2026".
    pub fn display_dates(&self) -> (String, Option<String>) {
        let published = self.effective_date();
        let updated = self
            .updated_at
            .filter(|updated| day(*updated) > day(published));
        (
            published.strftime("%B %-d, %Y").to_string(),
            updated.map(|u| u.strftime("%B %-d, %Y").to_string()),
        )
    }
}

/// The calendar day, in UTC.
fn day(moment: Timestamp) -> Date {
    moment.to_zoned_datetime(TimeZone::UTC).date()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Project {
    pub slug: String,
    pub title: String,
    /// A shorter name for the side list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
    /// One line, for the cards and the top of the project page.
    pub description: String,
    #[serde(default, skip)]
    pub content: String,
    /// The source code, if it's public.
    #[serde(default)]
    pub link: String,
    /// The slug of the paper about this project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    #[serde(default)]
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
    use jiff::civil::date;

    fn at(y: i16, m: i8, d: i8) -> Timestamp {
        let noon = date(y, m, d)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(TimeZone::UTC);
        noon.unwrap().timestamp()
    }

    fn status(
        created: Timestamp,
        published: Option<Timestamp>,
        updated: Option<Timestamp>,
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
