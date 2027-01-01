use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};

fn markdown_options() -> Options {
    // Enable CommonMark extensions for richer content, but exclude
    // ENABLE_SMART_PUNCTUATION so that literal characters like -- and
    // --- are not auto-converted to en/em dashes. Preserving literal
    // punctuation is intentional: see the preprocessing RAG post's
    // revision history for the prose-style reasoning.
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_MATH
        | Options::ENABLE_DEFINITION_LIST
        | Options::ENABLE_GFM
}

/// Markdown to HTML. `{{media}}` in the text becomes the address of the videos.
pub fn markdown_to_html(markdown: &str) -> String {
    let markdown = markdown.replace("{{media}}", crate::assets::media());
    let parser = Parser::new_ext(&markdown, markdown_options());
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

/// Markdown for a single line, such as a table cell: no paragraph around it.
pub fn markdown_inline(markdown: &str) -> String {
    let html = markdown_to_html(markdown);
    let html = html.trim();
    html.strip_prefix("<p>")
        .and_then(|html| html.strip_suffix("</p>"))
        .unwrap_or(html)
        .to_string()
}

/// The first paragraph, and everything after it.
pub fn split_intro(markdown: &str) -> (&str, &str) {
    let text = markdown.trim_start();
    text.split_once("\n\n").unwrap_or((text, ""))
}

/// The first paragraph as plain text, for search results and link previews.
/// Long ones stop at the last whole word that fits.
pub fn summary(markdown: &str) -> String {
    const LONGEST: usize = 160;
    let mut text = String::new();
    let mut in_paragraph = false;
    for event in Parser::new_ext(markdown, markdown_options()) {
        match event {
            Event::Start(Tag::Paragraph) => in_paragraph = true,
            Event::End(TagEnd::Paragraph) if !text.is_empty() => break,
            Event::Text(part) | Event::Code(part) if in_paragraph => text.push_str(&part),
            Event::SoftBreak | Event::HardBreak if in_paragraph => text.push(' '),
            _ => {}
        }
    }
    if text.chars().count() <= LONGEST {
        return text;
    }
    let cut: String = text.chars().take(LONGEST).collect();
    let whole_words = cut
        .rsplit_once(' ')
        .map_or(cut.as_str(), |(words, _)| words);
    format!("{}…", whole_words.trim_end_matches([',', '.', ';', ':']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_markdown_has_no_paragraph() {
        assert_eq!(
            markdown_inline("NYU, [FAMS](https://example.com)"),
            r#"NYU, <a href="https://example.com">FAMS</a>"#
        );
    }

    #[test]
    fn intro_is_the_first_paragraph() {
        assert_eq!(
            split_intro("\nOne.\n\nTwo.\n\nThree."),
            ("One.", "Two.\n\nThree.")
        );
        assert_eq!(split_intro("Only one."), ("Only one.", ""));
    }

    #[test]
    fn summary_is_short_plain_text() {
        assert_eq!(
            summary("# Title\n\nI *build* [robots](/x).\n\nMore."),
            "I build robots."
        );
        let long = summary(&"word ".repeat(60));
        assert!(long.ends_with("word…") && long.chars().count() <= 160);
    }
}
