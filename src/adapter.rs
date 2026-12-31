use chrono::Utc;

use crate::domain::{BlogPost, HasPublishStatus, PostSummary, Project};
use crate::port::{ContentWriter, PublishedReader, RepositoryError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::{fs, io};

pub struct MarkdownBlogPostRepository {
    content_dir: PathBuf,
    tags_cache: OnceLock<Arc<Vec<String>>>,
}

impl MarkdownBlogPostRepository {
    pub fn new(content_dir: PathBuf) -> Self {
        Self {
            content_dir,
            tags_cache: OnceLock::new(),
        }
    }
}

impl PublishedReader<BlogPost, PostSummary> for MarkdownBlogPostRepository {
    fn get_published(&self, slug: &str) -> Result<BlogPost, RepositoryError> {
        let (mut post, body) = get_published_entry::<BlogPost>(&self.content_dir, slug)?;
        post.content = body;
        Ok(post)
    }
    fn list_published(
        &self,
        page: u16,
        size: u16,
        tag: Option<&str>,
    ) -> Result<Vec<PostSummary>, RepositoryError> {
        let page = page.max(1);
        let size = size.max(1);
        let skip = (page as usize - 1) * size as usize;
        let names = read_sorted_entries(&self.content_dir)?;
        let mut matched: Vec<PostSummary> = Vec::new();

        for name in &names {
            let path = self.content_dir.join(name);
            let raw = read_file(&path)?;
            let (metadata, _body) = parse_metadata(&raw, &path)?;
            let item: PostSummary = deserialize(metadata, &path)?;

            if !item.status().is_published {
                continue;
            }
            if let Some(t) = tag
                && !item.tags.iter().any(|x| x.eq_ignore_ascii_case(t))
            {
                continue;
            }
            matched.push(item);
        }

        // Newest first, by published date (created date for unpublished
        // drafts). Sorting after collecting all matches lets the order
        // reflect dates rather than filename index.
        matched.sort_by_key(|m| std::cmp::Reverse(m.status().effective_date()));

        Ok(matched.into_iter().skip(skip).take(size as usize).collect())
    }

    fn tags(&self) -> Arc<Vec<String>> {
        cached_tags::<PostSummary>(&self.tags_cache, &self.content_dir, |p| &p.tags)
    }
}

impl ContentWriter for MarkdownBlogPostRepository {
    fn create(&self, slug: &str) -> Result<(), RepositoryError> {
        create_entry(&self.content_dir, slug, |suffix| {
            blog_scaffold(slug, suffix)
        })
    }
    fn update_status(&self, slug: &str) -> Result<(), RepositoryError> {
        update_status_entry::<BlogPost>(&self.content_dir, slug)
    }
}

/// Build the starting markdown for a new blog post. Includes the canonical
/// references skeleton so every post starts with the right structure: a rule
/// separator, a `## References` heading, and a commented footnote example.
/// The comment also records the one footnote gotcha worth knowing — the
/// renderer numbers footnotes by order of first reference in the prose, not
/// by the label you type, so labels should be kept in appearance order.
fn blog_scaffold(slug: &str, suffix: &str) -> String {
    format!(
        "---\nslug: {slug}\ntitle: \"\"\ntags: []\nimage_url: null\n{suffix}---\n\n\
         add content here\n\n\
         ---\n\n\
         ## References\n\n\
         <!-- Cite sources with footnotes. In the prose, mark a claim: ...claim.[^1]\n\
         \x20    Define the sources below. Footnotes render numbered by ORDER OF FIRST\n\
         \x20    REFERENCE in the text, not by label, so keep labels in appearance order.\n\
         [^1]: Author, [Title](https://example.com) -->\n"
    )
}

pub struct MarkdownProjectRepository {
    content_dir: PathBuf,
    tags_cache: OnceLock<Arc<Vec<String>>>,
}

impl MarkdownProjectRepository {
    pub fn new(content_dir: PathBuf) -> Self {
        Self {
            content_dir,
            tags_cache: OnceLock::new(),
        }
    }
}

impl PublishedReader<Project, Project> for MarkdownProjectRepository {
    fn get_published(&self, slug: &str) -> Result<Project, RepositoryError> {
        let (mut project, body) = get_published_entry::<Project>(&self.content_dir, slug)?;
        project.content = body;
        Ok(project)
    }
    fn list_published(
        &self,
        page: u16,
        size: u16,
        tag: Option<&str>,
    ) -> Result<Vec<Project>, RepositoryError> {
        let page = page.max(1);
        let size = size.max(1);
        let skip = (page as usize - 1) * size as usize;
        let names = read_sorted_entries(&self.content_dir)?;
        let mut matched: Vec<Project> = Vec::new();

        for name in &names {
            let path = self.content_dir.join(name);
            let raw = read_file(&path)?;
            let (metadata, _body) = parse_metadata(&raw, &path)?;
            let item: Project = deserialize(metadata, &path)?;

            if !item.status().is_published {
                continue;
            }
            if let Some(t) = tag
                && !item.tags.iter().any(|x| x.eq_ignore_ascii_case(t))
            {
                continue;
            }
            matched.push(item);
        }

        // Newest first, by published date (created date for unpublished
        // drafts). Sorting after collecting all matches lets the order
        // reflect dates rather than filename index.
        matched.sort_by_key(|m| std::cmp::Reverse(m.status().effective_date()));

        Ok(matched.into_iter().skip(skip).take(size as usize).collect())
    }

    fn tags(&self) -> Arc<Vec<String>> {
        cached_tags::<Project>(&self.tags_cache, &self.content_dir, |p| &p.tags)
    }
}

impl ContentWriter for MarkdownProjectRepository {
    fn create(&self, slug: &str) -> Result<(), RepositoryError> {
        create_entry(&self.content_dir, slug, |suffix| {
            format!(
                "---\nslug: {slug}\ntitle: \"\"\ndescription: \"\"\nlink: \"\"\ntags: []\nimage_url: null\ndemo: null\nvideo: null\n{suffix}---\n"
            )
        })
    }
    fn update_status(&self, slug: &str) -> Result<(), RepositoryError> {
        update_status_entry::<Project>(&self.content_dir, slug)
    }
}

fn create_entry<F>(content_dir: &Path, slug: &str, build_content: F) -> Result<(), RepositoryError>
where
    F: FnOnce(&str) -> String,
{
    match find_path_by_slug(content_dir, slug) {
        Ok(_) => return Err(RepositoryError::AlreadyExists(slug.to_string())),
        Err(RepositoryError::NotFound(_)) => {}
        Err(e) => return Err(e),
    }

    let index = next_index(content_dir)?;
    let path = build_entry_path(content_dir, slug, index);
    let created_at = Utc::now().to_rfc3339();

    let suffix = format!("created_at: {created_at}\nis_published: false\n");
    let content = build_content(&suffix);

    write_file(&path, &content)
}

fn update_status_entry<T>(content_dir: &Path, slug: &str) -> Result<(), RepositoryError>
where
    T: serde::de::DeserializeOwned + serde::Serialize + HasPublishStatus,
{
    let path = find_path_by_slug(content_dir, slug)?;
    let raw = read_file(&path)?;
    let (metadata, body) = parse_metadata(&raw, &path)?;
    let mut item: T = deserialize(metadata, &path)?;

    let now = Utc::now();
    let status = item.status_mut();
    status.is_published = !status.is_published;
    status.updated_at = Some(now);

    if status.is_published {
        status.published_at = Some(now);
    } else {
        status.published_at = None;
    }

    let new_metadata = serialize(&item)?;
    let output = format!("---\n{new_metadata}---\n{body}");
    write_file(&path, &output)
}

fn get_published_entry<T>(content_dir: &Path, slug: &str) -> Result<(T, String), RepositoryError>
where
    T: serde::de::DeserializeOwned + HasPublishStatus,
{
    let path = find_path_by_slug(content_dir, slug)?;
    let raw = read_file(&path)?;
    let (metadata, body) = parse_metadata(&raw, &path)?;
    let item: T = deserialize(metadata, &path)?;

    if !item.status().is_published {
        return Err(RepositoryError::NotFound(slug.to_string()));
    }

    Ok((item, body.to_string()))
}

fn read_file(path: &Path) -> Result<String, RepositoryError> {
    fs::read_to_string(path).map_err(|err| {
        RepositoryError::InOut(io::Error::new(
            err.kind(),
            format!("failed to read {}: {err}", path.display()),
        ))
    })
}

fn write_file(path: &Path, content: &str) -> Result<(), RepositoryError> {
    fs::write(path, content).map_err(|err| {
        RepositoryError::InOut(io::Error::new(
            err.kind(),
            format!("failed to write {}: {err}", path.display()),
        ))
    })
}

fn parse_metadata<'a>(raw: &'a str, path: &Path) -> Result<(&'a str, &'a str), RepositoryError> {
    raw.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("---\n"))
        .ok_or_else(|| {
            RepositoryError::InOut(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid metadata in {}", path.display()),
            ))
        })
}

fn deserialize<T: serde::de::DeserializeOwned>(
    data: &str,
    path: &Path,
) -> Result<T, RepositoryError> {
    yaml_serde::from_str(data).map_err(|err| {
        RepositoryError::InOut(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("failed to parse data in {}: {err}", path.display()),
        ))
    })
}

fn serialize<T: serde::Serialize>(value: &T) -> Result<String, RepositoryError> {
    yaml_serde::to_string(value).map_err(|err| {
        RepositoryError::InOut(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("failed to serialize data: {err}"),
        ))
    })
}

fn next_index(content_dir: &Path) -> Result<u16, RepositoryError> {
    let names = read_sorted_entries(content_dir)?;

    match names.last() {
        Some(name) => {
            let (index, _) = parse_filename(name)?;
            index.checked_add(1).ok_or_else(|| {
                RepositoryError::InOut(io::Error::other("index overflow: maximum entries reached"))
            })
        }
        None => Ok(1),
    }
}

fn build_entry_path(content_dir: &Path, slug: &str, index: u16) -> PathBuf {
    content_dir.join(format!("{:04}_{}.md", index, slug))
}

fn parse_filename(filename: &str) -> Result<(u16, &str), RepositoryError> {
    let (index_str, slug) = filename
        .strip_suffix(".md")
        .and_then(|name| name.split_once('_'))
        .ok_or_else(|| {
            RepositoryError::InOut(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid filename format: {filename}"),
            ))
        })?;
    let index = index_str.parse::<u16>().map_err(|_| {
        RepositoryError::InOut(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid index in filename: {filename}"),
        ))
    })?;

    Ok((index, slug))
}

fn find_path_by_slug(content_dir: &Path, slug: &str) -> Result<PathBuf, RepositoryError> {
    let names = read_sorted_entries(content_dir)?;

    names
        .iter()
        .find(|name| {
            name.strip_suffix(".md")
                .and_then(|s| s.split_once('_'))
                .map(|(_, s)| s == slug)
                .unwrap_or(false)
        })
        .map(|name| content_dir.join(name))
        .ok_or_else(|| RepositoryError::NotFound(slug.to_string()))
}

fn read_sorted_entries(content_dir: &Path) -> Result<Vec<String>, RepositoryError> {
    let entries = fs::read_dir(content_dir).map_err(|e| {
        RepositoryError::InOut(io::Error::new(
            e.kind(),
            format!("failed to read {}: {e}", content_dir.display()),
        ))
    })?;

    let mut names: Vec<String> = Vec::new();

    for result in entries {
        let entry = result.map_err(|e| {
            RepositoryError::InOut(io::Error::new(
                e.kind(),
                format!("failed to read entry: {e}"),
            ))
        })?;

        let name = entry.file_name().into_string().map_err(|os_str| {
            RepositoryError::InOut(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("non-UTF8 filename: {os_str:?}"),
            ))
        })?;

        names.push(name);
    }

    names.sort();
    Ok(names)
}

/// Normalize tags to lowercase, sort alphabetically, and remove duplicates,
/// so tags differing only by case (e.g. "React" and "react") collapse into a
/// single filter entry. Tag matching elsewhere is likewise case-insensitive.
fn dedup_sort_tags(mut tags: Vec<String>) -> Vec<String> {
    for tag in &mut tags {
        *tag = tag.to_lowercase();
    }
    tags.sort();
    tags.dedup();
    tags
}

/// Return the cached tag list, computing and caching it on first success.
/// A scan error is logged and an empty list returned WITHOUT caching, so a
/// transient filesystem error at first call doesn't poison the cache for the
/// life of the process — the next call retries.
fn cached_tags<T>(
    cache: &OnceLock<Arc<Vec<String>>>,
    content_dir: &Path,
    extract_tags: impl Fn(&T) -> &[String],
) -> Arc<Vec<String>>
where
    T: serde::de::DeserializeOwned + HasPublishStatus,
{
    if let Some(tags) = cache.get() {
        return tags.clone();
    }
    match collect_published_tags::<T>(content_dir, extract_tags) {
        Ok(tags) => cache.get_or_init(|| Arc::new(tags)).clone(),
        Err(e) => {
            eprintln!("failed to compute tags from {}: {e}", content_dir.display());
            Arc::new(Vec::new())
        }
    }
}

/// Gather the deduplicated, normalized tags across every published entry in a
/// content directory. `T` is the metadata type to deserialize (it carries the
/// publish status and tags). Errors reading an individual entry abort the
/// scan, matching the rest of the repository's behavior.
fn collect_published_tags<T>(
    content_dir: &Path,
    extract_tags: impl Fn(&T) -> &[String],
) -> Result<Vec<String>, RepositoryError>
where
    T: serde::de::DeserializeOwned + HasPublishStatus,
{
    let names = read_sorted_entries(content_dir)?;
    let mut all_tags: Vec<String> = Vec::new();

    for name in &names {
        let path = content_dir.join(name);
        let raw = read_file(&path)?;
        let (metadata, _body) = parse_metadata(&raw, &path)?;
        let item: T = deserialize(metadata, &path)?;
        if item.status().is_published {
            all_tags.extend(extract_tags(&item).iter().cloned());
        }
    }

    Ok(dedup_sort_tags(all_tags))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Guards against malformed frontmatter in real content files (e.g. an
    // unquoted YAML scalar containing a colon), which otherwise only surfaces
    // at runtime as a parse failure across the whole content directory.
    #[test]
    fn real_project_content_parses() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/projects");
        let repo = MarkdownProjectRepository::new(dir);
        let projects = repo
            .list_published(1, 1000, None)
            .expect("all project frontmatter must parse");
        assert!(
            projects.iter().any(|p| p.slug == "ai-task-manager"),
            "ai-task-manager project should be present and published"
        );
        // Sanity: the demo wiring field is set.
        let tm = projects
            .iter()
            .find(|p| p.slug == "ai-task-manager")
            .unwrap();
        assert_eq!(tm.demo.as_deref(), Some("task-manager"));
    }

    #[test]
    fn dedup_sort_tags_dedups_and_sorts() {
        let input = vec![
            "rag".to_string(),
            "llm".to_string(),
            "ai".to_string(),
            "rag".to_string(),
            "postgres".to_string(),
            "ai".to_string(),
        ];
        let out = dedup_sort_tags(input);
        assert_eq!(out, vec!["ai", "llm", "postgres", "rag"]);
    }

    #[test]
    fn dedup_sort_tags_normalizes_case() {
        let input = vec![
            "React".to_string(),
            "react".to_string(),
            "REACT".to_string(),
            "Rust".to_string(),
        ];
        let out = dedup_sort_tags(input);
        assert_eq!(out, vec!["react", "rust"]);
    }

    #[test]
    fn parse_filename_cases() {
        let cases = vec![
            ("001_my-post.md", Ok((1, "my-post"))),
            // index is greater than u16
            ("65536_my-post.md", Err("InOut")),
            // index is NaN
            ("nan_hello.md", Err("InOut")),
            // index is missing
            ("invalid", Err("InOut")),
            // no underscore
            ("002-underscore.md", Err("InOut")),
        ];

        for (input, expected) in cases {
            let result = parse_filename(input);
            match expected {
                Ok(val) => assert_eq!(result.unwrap(), val, "failed for: {input}"),
                Err(variant) => {
                    let err = result.unwrap_err();
                    let is_match = matches!((variant, &err), ("InOut", RepositoryError::InOut(_)));
                    assert!(is_match, "expected {variant} for {input}, got {err:?}");
                }
            }
        }
    }

    #[test]
    fn parse_metadata_cases() {
        let path = Path::new("test.md");

        let cases = vec![
            // valid: metadata and body
            (
                "---\ntitle: hello\n---\nbody content",
                Ok(("title: hello\n", "body content")),
            ),
            // valid: metadata with empty body
            ("---\nkey: val\n---\n", Ok(("key: val\n", ""))),
            // invalid: no frontmatter delimiters
            ("no frontmatter", Err("InOut")),
            // invalid: missing closing delimiter
            ("---\nmissing closing", Err("InOut")),
            // invalid: empty string
            ("", Err("InOut")),
        ];

        for (input, expected) in cases {
            let result = parse_metadata(input, path);
            match expected {
                Ok(val) => assert_eq!(result.unwrap(), val, "failed for: {input}"),
                Err(variant) => {
                    let err = result.unwrap_err();
                    let is_match = matches!((variant, &err), ("InOut", RepositoryError::InOut(_)));
                    assert!(is_match, "expected {variant} for {input}, got {err:?}");
                }
            }
        }
    }

    #[test]
    fn blog_scaffold_includes_references_skeleton() {
        let suffix = "created_at: 2026-01-01T00:00:00Z\nis_published: false\n";
        let body = blog_scaffold("my-post", suffix);

        // Frontmatter still present and slug-filled.
        assert!(body.contains("slug: my-post"));
        assert!(body.contains(suffix));
        // References skeleton scaffolded so the author starts from the
        // canonical format and can't forget the section.
        assert!(
            body.contains("\n---\n"),
            "missing horizontal-rule separator"
        );
        assert!(body.contains("## References"));
        assert!(
            body.contains("[^1]:"),
            "missing footnote definition example"
        );
        assert!(
            body.contains("ORDER OF FIRST"),
            "missing numbering gotcha note"
        );
    }

    #[test]
    fn build_entry_path_cases() {
        let cases: Vec<((&str, &str, u16), &str)> = vec![
            // standard directory, filename, and index
            (
                ("content/blog", "my-post", 1),
                "content/blog/0001_my-post.md",
            ),
            // index is 0
            (("content/blog", "hello", 0), "content/blog/0000_hello.md"),
        ];

        for ((dir, slug, index), expected) in cases {
            assert_eq!(
                build_entry_path(Path::new(dir), slug, index),
                PathBuf::from(expected),
                "failed for: {dir}, {slug}, {index}"
            );
        }
    }
}
