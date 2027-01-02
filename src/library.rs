//! Content that isn't a post or a project: papers, the reading list, the About
//! page, and the dated updates inside a project.
//!
//! Like the rest of the site, everything is read from `content/` when a page
//! asks for it. The tests load every real file, so a typo fails the build
//! instead of leaving a page empty.

use std::fs;
use std::path::Path;

use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};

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

/// What happened in one month, for the log on the homepage.
#[derive(Deserialize)]
pub struct Month {
    /// As shown, e.g. "Jan 2027".
    pub month: String,
    /// One line each, newest first. Markdown, so they can link.
    pub events: Vec<String>,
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
    /// A 3D model to take apart, from `content/models/`. Its sketch opens it.
    #[serde(default, deserialize_with = "model_by_name")]
    pub model: Option<Model>,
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

/// The views of a model that you can turn, and what to call them.
pub const MODEL_VIEWS: [(&str, &str); 3] =
    [("solid", "solid"), ("cut", "cut open"), ("apart", "apart")];

/// How many pictures go around a model in each view: `solid0.avif`, a
/// larger `solid0-large.avif` for zooming in, and so on.
pub const MODEL_TURNS: usize = 12;

/// Something to look at from every side and take apart. Its pictures, and the
/// outlines you can point at, are in `static/models/<slug>/`.
#[derive(Deserialize)]
pub struct Model {
    #[serde(skip)]
    pub slug: String,
    pub title: String,
    /// What the wiring drawing shows, for people who can't see it.
    pub wiring: String,
    pub groups: Vec<PartGroup>,
    pub prints: Option<Prints>,
}

/// Files for printing a model, in `static/models/<slug>/print/`.
#[derive(Deserialize)]
pub struct Prints {
    /// One zip with every file in it.
    pub all: String,
    pub files: Vec<Print>,
    /// Who made the original, and the license. HTML, so it can link.
    pub credit: String,
}

#[derive(Deserialize)]
pub struct Print {
    pub file: String,
    pub name: String,
    pub detail: String,
}

impl Model {
    /// The address of one of its print files, e.g. `models/next-duck/print/beak.3mf`.
    pub fn print(&self, file: &str) -> String {
        format!("models/{}/print/{file}", self.slug)
    }

    /// How big a print file is, e.g. "550 KB" or "3.0 MB".
    pub fn print_size(&self, file: &str) -> String {
        let path = Path::new("static").join(self.print(file));
        let bytes = fs::metadata(path).map_or(0, |file| file.len()) as f64;
        if bytes < 1e6 {
            format!("{:.0} KB", bytes / 1e3)
        } else {
            format!("{:.1} MB", bytes / 1e6)
        }
    }
}

#[derive(Deserialize)]
pub struct PartGroup {
    pub name: Option<String>,
    pub parts: Vec<Part>,
}

#[derive(Deserialize)]
pub struct Part {
    /// Its number in the list and on the outlines, counted from 1.
    #[serde(skip)]
    pub number: usize,
    pub name: String,
    pub detail: String,
    pub count: Option<u16>,
}

pub fn model(slug: &str) -> Result<Model, RepositoryError> {
    let mut model: Model = read_yaml(&format!("content/models/{slug}.yaml"))?;
    model.slug = slug.to_string();
    let parts = model.groups.iter_mut().flat_map(|group| &mut group.parts);
    for (i, part) in parts.enumerate() {
        part.number = i + 1;
    }
    Ok(model)
}

fn model_by_name<'de, D: Deserializer<'de>>(name: D) -> Result<Option<Model>, D::Error> {
    let slug = String::deserialize(name)?;
    model(&slug).map(Some).map_err(D::Error::custom)
}

pub fn reading() -> Result<Vec<Reading>, RepositoryError> {
    read_yaml("content/reading.yaml")
}

/// Current events, newest first.
pub fn events() -> Result<Vec<Month>, RepositoryError> {
    read_yaml("content/events.yaml")
}

fn read_yaml<T: DeserializeOwned>(path: &str) -> Result<T, RepositoryError> {
    yaml_serde::from_str(&fs::read_to_string(path)?)
        .map_err(|err| RepositoryError::InOut(std::io::Error::other(format!("{path}: {err}"))))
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
    fn events_load_and_no_month_is_empty() {
        let months = events().unwrap();
        assert!(!months.is_empty());
        assert!(months.iter().all(|month| !month.events.is_empty()));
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

    #[test]
    fn models_have_every_picture_and_their_outlines_name_real_parts() {
        for file in fs::read_dir("content/models").unwrap().flatten() {
            let path = file.path();
            let model = model(path.file_stem().unwrap().to_str().unwrap()).unwrap();
            let files = format!("static/models/{}", model.slug);
            for picture in ["side", "side-large", "sheet", "wire", "wire-large"] {
                exists(&format!("{files}/{picture}.avif"));
            }
            for (view, _) in MODEL_VIEWS {
                for turn in 0..MODEL_TURNS {
                    exists(&format!("{files}/{view}{turn}.avif"));
                    exists(&format!("{files}/{view}{turn}-large.avif"));
                }
            }
            if let Some(prints) = &model.prints {
                let names = prints.files.iter().map(|print| &print.file);
                for file in names.chain([&prints.all]) {
                    exists(&format!("static/{}", model.print(file)));
                }
            }
            let parts: usize = model.groups.iter().map(|group| group.parts.len()).sum();
            for view in ["solid", "cut", "apart", "wire"] {
                let zones = fs::read_to_string(format!("{files}/{view}.json")).unwrap();
                for zone in zones.split("[").filter(|zone| zone.contains(",\"M")) {
                    let part: usize = zone.split(',').next().unwrap().parse().unwrap();
                    assert!((1..=parts).contains(&part), "no part {part}");
                }
            }
        }
    }
}
