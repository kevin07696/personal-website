use pulldown_cmark::{Options, Parser, html};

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
}
