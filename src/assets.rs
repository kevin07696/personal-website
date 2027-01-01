//! Links to static files that change when the files do.

use std::env;
use std::fmt::Display;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::Path;
use std::sync::LazyLock;

/// A short hash of the styles, scripts and PDFs in `static/`, worked out once at
/// startup. Browsers cache static files for a day, so without it a visitor could
/// see a new page with yesterday's styles right after a deploy.
static VERSION: LazyLock<String> = LazyLock::new(|| version(Path::new("static")));

/// The address of a file in `static/`, e.g. `site.css` is `/static/site.css?v=1a2b3c4d`.
pub fn url(file: impl Display) -> String {
    format!("/static/{file}?v={}", *VERSION)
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
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext == "css" || ext == "js" || ext == "pdf")
        })
        .collect();
    files.sort();

    let mut hasher = DefaultHasher::new();
    for file in files {
        hasher.write(&fs::read(file).unwrap_or_default());
    }
    format!("{:08x}", hasher.finish() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_changes_when_a_stylesheet_changes() {
        let dir = std::env::temp_dir().join(format!("assets-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("site.css"), "a{}").unwrap();
        let before = version(&dir);
        assert_eq!(
            before,
            version(&dir),
            "the same files give the same version"
        );

        fs::write(dir.join("site.css"), "b{}").unwrap();
        assert_ne!(before, version(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }
}
