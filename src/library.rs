//! Content that isn't a post or a project: papers, the reading list, the About
//! page, and the dated updates inside a project.
//!
//! Like the rest of the site, everything is read from `content/` when a page
//! asks for it. The tests load every real file, so a typo fails the build
//! instead of leaving a page empty.

use std::fs;
use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::adapter::{read_entry, read_sorted_entries};
use crate::port::RepositoryError;

#[derive(Deserialize)]
pub struct Reading {
    pub title: String,
    pub about: String,
    /// Authors and year, e.g. "Yu et al., 2025".
    pub by: String,
    pub link: String,
    #[serde(default)]
    pub now: bool,
}

#[derive(Deserialize)]
pub struct Paper {
    pub slug: String,
    pub title: String,
    pub short_title: String,
    pub summary: String,
    pub year: u16,
    /// File name in `static/papers/`.
    pub pdf: String,
    /// The paper itself, as HTML.
    #[serde(skip)]
    pub body: String,
}

#[derive(Deserialize, Default)]
pub struct About {
    pub photos: Vec<Photo>,
    pub background: Vec<Job>,
    #[serde(skip)]
    pub body: String,
}

#[derive(Deserialize)]
pub struct Photo {
    pub name: String,
    pub caption: String,
}

#[derive(Deserialize)]
pub struct Job {
    pub since: String,
    pub what: String,
    #[serde(rename = "where")]
    pub place: String,
}

/// One dated entry in a project's log.
#[derive(Deserialize)]
pub struct Update {
    pub title: String,
    pub date: String,
    pub tools: String,
    /// Which moving sketch sits beside it. See `static/duck.js`.
    pub sketch: String,
    pub gallery: Option<Gallery>,
    #[serde(skip)]
    pub body: String,
}

#[derive(Deserialize)]
pub struct Gallery {
    pub title: String,
    /// Taller pictures, for clips filmed upright.
    #[serde(default)]
    pub tall: bool,
    pub items: Vec<GalleryItem>,
}

#[derive(Deserialize)]
pub struct GalleryItem {
    /// Picture in `static/images/projects/<project>/`, also the video's still.
    pub name: String,
    pub video: Option<String>,
    pub title: String,
    pub text: String,
    /// What a photo shows, for people who can't see it.
    #[serde(default)]
    pub alt: String,
}

pub fn reading() -> Result<Vec<Reading>, RepositoryError> {
    let list = fs::read_to_string("content/reading.yaml")?;
    yaml_serde::from_str(&list).map_err(|err| {
        RepositoryError::InOut(std::io::Error::other(format!(
            "content/reading.yaml: {err}"
        )))
    })
}

pub fn about() -> Result<About, RepositoryError> {
    let (mut about, body) = read_entry::<About>(Path::new("content/about.md"))?;
    about.body = body;
    Ok(about)
}

/// Every paper, newest first.
pub fn papers() -> Result<Vec<Paper>, RepositoryError> {
    newest_first(Path::new("content/papers"), |paper: &mut Paper, body| {
        paper.body = body;
    })
}

/// A project's log, newest first. Most projects don't have one.
pub fn updates(project: &str) -> Result<Vec<Update>, RepositoryError> {
    let dir = Path::new("content/updates").join(project);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    newest_first(&dir, |update: &mut Update, body| update.body = body)
}

/// Files are numbered in the order they were added.
fn newest_first<T: DeserializeOwned>(
    dir: &Path,
    set_body: impl Fn(&mut T, String),
) -> Result<Vec<T>, RepositoryError> {
    let mut entries = Vec::new();
    for name in read_sorted_entries(dir)?.into_iter().rev() {
        let (mut entry, body) = read_entry::<T>(&dir.join(name))?;
        set_body(&mut entry, body);
        entries.push(entry);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exists(path: &str) {
        assert!(Path::new(path).is_file(), "missing {path}");
    }

    #[test]
    fn reading_list_loads() {
        let list = reading().unwrap();
        assert!(list.iter().any(|paper| paper.now));
    }

    #[test]
    fn about_loads_and_its_photos_exist() {
        for photo in about().unwrap().photos {
            exists(&format!("static/images/about/{}.webp", photo.name));
            exists(&format!("static/images/about/{}-small.webp", photo.name));
        }
    }

    #[test]
    fn papers_load_and_their_files_exist() {
        for paper in papers().unwrap() {
            exists(&format!("static/papers/{}", paper.pdf));
            for image in paper.body.split("src=\"/").skip(1) {
                exists(image.split('"').next().unwrap());
            }
        }
    }

    #[test]
    fn project_logs_load_and_their_pictures_exist() {
        for project in fs::read_dir("content/updates").unwrap().flatten() {
            let project = project.file_name().into_string().unwrap();
            for update in updates(&project).unwrap() {
                for item in update.gallery.into_iter().flat_map(|gallery| gallery.items) {
                    exists(&format!(
                        "static/images/projects/{project}/{}.webp",
                        item.name
                    ));
                }
            }
        }
        assert!(updates("no-such-project").unwrap().is_empty());
    }
}
