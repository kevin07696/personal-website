//! The side list: where you are, plus one level down.
//!
//! The homepage lists the projects and papers it shows, and nothing else. A page
//! in a section shows the path to it and everything beside it. Either way the
//! list stays short however big the site gets.

/// The parts of the site in the toolbar and the side list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    About,
    Projects,
    Blog,
    Papers,
    Reading,
}

impl Section {
    /// In side list order.
    const ALL: [Section; 5] = [
        Section::About,
        Section::Projects,
        Section::Blog,
        Section::Papers,
        Section::Reading,
    ];

    fn name(self) -> &'static str {
        match self {
            Section::About => "About",
            Section::Projects => "Projects",
            Section::Blog => "Blog",
            Section::Papers => "Papers",
            Section::Reading => "Reading",
        }
    }

    fn href(self) -> &'static str {
        match self {
            Section::About => "/about",
            Section::Projects => "/projects/list",
            Section::Blog => "/blog/list",
            Section::Papers => "/papers",
            Section::Reading => "/reading",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Section::About => "About: who I am and how I got here",
            Section::Projects => "Projects: see everything I have built",
            Section::Blog => "Blog: read my posts",
            Section::Papers => "Papers: research I have written",
            Section::Reading => "Reading: papers I have been reading",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Section::About => PERSON,
            Section::Projects => CUBE,
            Section::Blog => PENCIL,
            Section::Papers => PAGES,
            Section::Reading => BOOK,
        }
    }

    /// The icon and hint for a page inside this section.
    fn child(self) -> (&'static str, &'static str) {
        match self {
            Section::Projects => (SKETCH, "see the project"),
            Section::Papers => (DOCUMENT, "read the paper"),
            _ => (DOCUMENT, "read the post"),
        }
    }
}

/// A page inside a section, as the side list needs it.
pub struct Child {
    pub href: String,
    pub title: String,
    /// A shorter name for the list, when the title is long.
    pub short_title: Option<String>,
}

pub struct Row {
    pub href: String,
    pub name: String,
    /// Shown in the bottom bar when you point at the row.
    pub hint: String,
    /// Path data for an 18 by 18 icon.
    pub icon: &'static str,
    /// How far in the row sits: 1 for a section, 2 for a page in it.
    pub depth: u8,
    /// The last row at its depth, where the connecting line stops.
    pub last: bool,
    /// A page whose section has another one below it, so that line runs past.
    pub passed: bool,
    /// The page you are on.
    pub current: bool,
}

pub struct SideList {
    /// The section the page belongs to, lit up in the toolbar.
    pub section: Option<Section>,
    pub rows: Vec<Row>,
    /// Whether this is the homepage itself.
    pub at_home: bool,
}

impl SideList {
    /// The projects and papers shown on the homepage.
    pub fn home(projects: Vec<Child>, papers: Vec<Child>) -> Self {
        let mut rows = vec![section_row(Section::Projects, false, false)];
        rows.extend(child_rows(Section::Projects, projects, None, true));
        rows.push(section_row(Section::Papers, true, false));
        rows.extend(child_rows(Section::Papers, papers, None, false));
        Self {
            section: None,
            rows,
            at_home: true,
        }
    }

    /// Every section, for a page that isn't in any of them.
    pub fn lost() -> Self {
        let last = Section::ALL.len() - 1;
        let rows = Section::ALL
            .iter()
            .enumerate()
            .map(|(i, section)| section_row(*section, i == last, false))
            .collect();
        Self {
            section: None,
            rows,
            at_home: false,
        }
    }

    /// A section's own page, or the page at `current` inside it.
    pub fn section(section: Section, children: Vec<Child>, current: Option<&str>) -> Self {
        let mut rows = vec![section_row(section, true, current.is_none())];
        rows.extend(child_rows(section, children, current, false));
        Self {
            section: Some(section),
            rows,
            at_home: false,
        }
    }

    /// Whether the toolbar button for a section should look pressed.
    pub fn is_in(&self, name: &str) -> bool {
        self.section.is_some_and(|section| section.name() == name)
    }
}

/// Rows for the pages inside a section. `passed` says another section follows.
fn child_rows(
    section: Section,
    children: Vec<Child>,
    current: Option<&str>,
    passed: bool,
) -> impl Iterator<Item = Row> {
    let (icon, action) = section.child();
    let count = children.len();
    children.into_iter().enumerate().map(move |(i, child)| {
        let subject = child.title.split(':').next().unwrap_or_default();
        Row {
            hint: format!("{subject}: {action}"),
            current: current == Some(child.href.as_str()),
            name: child.short_title.unwrap_or(child.title),
            href: child.href,
            icon,
            depth: 2,
            last: i + 1 == count,
            passed,
        }
    })
}

fn section_row(section: Section, last: bool, current: bool) -> Row {
    Row {
        href: section.href().to_string(),
        name: section.name().to_string(),
        hint: section.hint().to_string(),
        icon: section.icon(),
        depth: 1,
        last,
        passed: false,
        current,
    }
}

const PERSON: &str = "M2.5 16.5a6.5 6 0 0 1 13 0zM9 1.5a3.2 3.2 0 1 0 .01 0z";
const CUBE: &str = "M9 1.5l7 3.8L9 9 2 5.3zM2 5.3v7.4l7 3.8V9M16 5.3v7.4l-7 3.8";
const PENCIL: &str = "M11 2.5l4 4L6.5 15h-4v-4zM9 4.5l4 4M10 15h5.5";
const PAGES: &str = "M5.5 1.5h9v12h-9zM5.5 4.5h-2v12h9v-3M8 5h4M8 8h4";
const BOOK: &str = "M9 4.5C7 3 4 2.5 1.5 3v11c2.5-.5 5.5 0 7.5 1.5 2-1.5 5-2 7.5-1.5V3C14 2.5 11 3 9 4.5zM9 4.5v11";
const SKETCH: &str = "M2 14L6 4L16 12ZM4.5 2.5h3v3h-3zM.5 12.5h3v3h-3zM14.5 10.5h3v3h-3z";
const DOCUMENT: &str = "M4 1.5h7l3.5 3.5V16.5H4zM11 1.5V5h3.5M6.5 9h5M6.5 12h5";

#[cfg(test)]
mod tests {
    use super::*;

    fn children() -> Vec<Child> {
        vec![
            Child {
                href: "/blog/one".into(),
                title: "One".into(),
                short_title: None,
            },
            Child {
                href: "/blog/two".into(),
                title: "Two: a long story".into(),
                short_title: Some("Two".into()),
            },
        ]
    }

    fn names(list: &SideList) -> Vec<&str> {
        list.rows.iter().map(|row| row.name.as_str()).collect()
    }

    #[test]
    fn home_lists_the_projects_and_papers_it_shows() {
        let list = SideList::home(children(), children());
        assert_eq!(
            names(&list),
            ["Projects", "One", "Two", "Papers", "One", "Two"]
        );
        assert!(list.at_home && list.rows.iter().all(|row| !row.current));
        // The line from Projects down to Papers runs past the projects only.
        let passed: Vec<bool> = list.rows.iter().map(|row| row.passed).collect();
        assert_eq!(passed, [false, true, true, false, false, false]);
    }

    #[test]
    fn a_lost_page_lists_the_sections() {
        let list = SideList::lost();
        assert_eq!(
            names(&list),
            ["About", "Projects", "Blog", "Papers", "Reading"]
        );
        assert!(!list.at_home);
    }

    #[test]
    fn a_post_shows_its_section_and_the_posts_beside_it() {
        let list = SideList::section(Section::Blog, children(), Some("/blog/two"));
        assert_eq!(names(&list), ["Blog", "One", "Two"]);
        let current: Vec<bool> = list.rows.iter().map(|row| row.current).collect();
        assert_eq!(current, [false, false, true]);
        assert_eq!(list.rows[2].hint, "Two: read the post");
        assert!(list.is_in("Blog") && !list.is_in("Projects"));
    }

    #[test]
    fn a_section_page_is_the_current_one() {
        let list = SideList::section(Section::Blog, children(), None);
        assert!(list.rows[0].current);
        assert!(!list.rows[1].current && !list.rows[2].current);
    }
}
