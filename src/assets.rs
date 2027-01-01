//! Links to static files that change when the files do.

use std::env;
use std::fmt::Display;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::Path;
use std::sync::LazyLock;

/// A short hash of everything in `static/` except the videos, worked out once at
/// startup. It gives a file a new address when anything changes, so browsers can
/// keep their copy and still never show yesterday's styles after a deploy.
static VERSION: LazyLock<String> = LazyLock::new(|| version(Path::new("static")));

/// The address of a file in `static/`, e.g. `site.css` is `/static/site.css?v=1a2b3c4d`.
pub fn url(file: impl Display) -> String {
    format!("/static/{file}?v={}", *VERSION)
}

/// How long a browser may keep a static file. An address with this version in it
/// always means the same file, and so does a font, so those last a year. The
/// version has to match: during a deploy the old site may be asked for a new file.
pub fn cache_control(path: &str, query: Option<&str>) -> &'static str {
    let current = query.and_then(|query| query.strip_prefix("v=")) == Some(VERSION.as_str());
    if current || path.starts_with("/static/fonts/") {
        "public, max-age=31536000, immutable"
    } else {
        "public, max-age=86400"
    }
}

/// Where videos are served from. They are too big for the repo, so `MEDIA_URL`
/// points at the storage bucket on the live site. Without it, they come from
/// `static/videos/`, which Git ignores.
pub fn media() -> &'static str {
    static MEDIA: LazyLock<String> =
        LazyLock::new(|| env::var("MEDIA_URL").unwrap_or_else(|_| "/static/videos".to_string()));
    &MEDIA
}

fn version(dir: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    hash_files(dir, &mut hasher);
    format!("{:08x}", hasher.finish() as u32)
}

fn hash_files(dir: &Path, hasher: &mut DefaultHasher) {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if !path.is_dir() {
            hasher.write(&fs::read(path).unwrap_or_default());
        } else if !path.ends_with("videos") {
            hash_files(&path, hasher);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_changes_when_any_file_changes_but_not_a_video() {
        let dir = std::env::temp_dir().join(format!("assets-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("sketches")).unwrap();
        fs::create_dir(dir.join("videos")).unwrap();
        fs::write(dir.join("sketches/duck.json"), "[1]").unwrap();
        let before = version(&dir);
        fs::write(dir.join("videos/duck.mp4"), "moving").unwrap();
        assert_eq!(before, version(&dir));

        fs::write(dir.join("sketches/duck.json"), "[2]").unwrap();
        assert_ne!(before, version(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }
}
