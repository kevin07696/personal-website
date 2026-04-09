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

pub fn markdown_to_html(markdown: &str) -> String {
    let parser = Parser::new_ext(markdown, markdown_options());
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

pub fn markdown_to_preview(markdown: &str, max_chars: usize) -> String {
    let parser = Parser::new_ext(markdown, markdown_options());
    let mut plain = String::new();

    for event in parser {
        match event {
            Event::Text(text) | Event::Code(text) => plain.push_str(&text),
            Event::SoftBreak | Event::HardBreak => plain.push(' '),
            Event::Start(Tag::Paragraph) if !plain.is_empty() => plain.push(' '),
            Event::End(TagEnd::Paragraph) => plain.push(' '),
            _ => {}
        }
        if plain.len() >= max_chars + 50 {
            break;
        }
    }

    let trimmed = plain.trim();
    if trimmed.len() <= max_chars {
        trimmed.to_string()
    } else {
        let truncated = &trimmed[..trimmed[..max_chars].rfind(' ').unwrap_or(max_chars)];
        format!("{truncated}...")
    }
}
