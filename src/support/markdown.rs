use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd, html};

use crate::support::mentions::{Token, token_at};

/// Renders repository Markdown (READMEs and friends) to HTML that is safe to place in a page.
/// Raw HTML in the source is dropped, and links or images with schemes other than `http`,
/// `https`, and `mailto` are neutralized.
pub fn render(source: &str) -> String {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES;

    let events: Vec<Event<'_>> = Parser::new_ext(source, options)
        .filter_map(|event| match event {
            Event::Html(_) | Event::InlineHtml(_) => None,
            Event::Start(tag) => Some(Event::Start(sanitize(tag))),
            other => Some(other),
        })
        .collect();

    let mut output = String::new();
    html::push_html(&mut output, events.into_iter());

    output
}

/// Renders Markdown like [`render`], and turns `@name` mentions and `#123` references in plain
/// text into links when the given callbacks return an `href`. Code blocks, inline code and text
/// already inside a link are left alone.
pub fn render_linked<'a>(
    source: &'a str,
    mention_href: &dyn Fn(&str) -> Option<String>,
    reference_href: &dyn Fn(i64) -> Option<String>,
) -> String {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES;
    let mut events: Vec<Event<'a>> = Vec::new();
    let mut code_depth = 0usize;
    let mut link_depth = 0usize;
    for event in Parser::new_ext(source, options) {
        match event {
            Event::Html(_) | Event::InlineHtml(_) => {}
            Event::Start(Tag::CodeBlock(kind)) => {
                code_depth += 1;
                events.push(Event::Start(Tag::CodeBlock(kind)));
            }
            Event::Start(tag) => {
                if matches!(tag, Tag::Link { .. }) {
                    link_depth += 1;
                }
                events.push(Event::Start(sanitize(tag)));
            }
            Event::End(end) => {
                match end {
                    TagEnd::CodeBlock => code_depth = code_depth.saturating_sub(1),
                    TagEnd::Link => link_depth = link_depth.saturating_sub(1),
                    _ => {}
                }
                events.push(Event::End(end));
            }
            Event::Text(text) if code_depth == 0 && link_depth == 0 => {
                link_text(&text, mention_href, reference_href, &mut events);
            }
            other => events.push(other),
        }
    }

    let mut output = String::new();
    html::push_html(&mut output, events.into_iter());

    output
}

fn link_text<'a>(
    text: &str,
    mention_href: &dyn Fn(&str) -> Option<String>,
    reference_href: &dyn Fn(i64) -> Option<String>,
    events: &mut Vec<Event<'a>>,
) {
    let mut plain_start = 0usize;
    let mut index = 0usize;
    while index < text.len() {
        let Some((token, end)) = token_at(text, index) else {
            index += 1;
            continue;
        };
        let Some(href) = (match &token {
            Token::Mention(name) => mention_href(name),
            Token::Reference(number) => reference_href(*number),
        }) else {
            index = end;
            continue;
        };
        if plain_start < index {
            events.push(Event::Text(CowStr::from(text[plain_start..index].to_owned())));
        }
        let label = text[index..end].to_owned();
        events.push(Event::Start(Tag::Link {
            link_type: LinkType::Inline,
            dest_url: CowStr::from(href),
            title: CowStr::Borrowed(""),
            id: CowStr::Borrowed(""),
        }));
        events.push(Event::Text(CowStr::from(label)));
        events.push(Event::End(TagEnd::Link));
        plain_start = end;
        index = end;
    }
    if plain_start < text.len() {
        events.push(Event::Text(CowStr::from(text[plain_start..].to_owned())));
    }
}

fn sanitize<'a>(tag: Tag<'a>) -> Tag<'a> {
    match tag {
        Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        } => Tag::Link {
            link_type,
            dest_url: safe_url(dest_url),
            title,
            id,
        },
        Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        } => Tag::Image {
            link_type,
            dest_url: safe_url(dest_url),
            title,
            id,
        },
        other => other,
    }
}

fn safe_url(url: CowStr<'_>) -> CowStr<'_> {
    let trimmed = url.trim();

    let scheme = trimmed.split([':', '/', '?', '#']).next().unwrap_or_default();

    let has_scheme = trimmed.starts_with(|c: char| c.is_ascii_alphabetic()) && trimmed[scheme.len()..].starts_with(':');

    if has_scheme {
        match scheme.to_ascii_lowercase().as_str() {
            "http" | "https" | "mailto" => url,
            _ => CowStr::Borrowed("#"),
        }
    } else {
        url
    }
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn drops_raw_html() {
        let html = render("hi <script>alert(1)</script>");

        assert!(!html.contains("<script>"));
    }

    #[test]
    fn neutralizes_unsafe_links() {
        let html = render("[click](javascript:alert(1)) and [ok](https://example.com)");

        assert!(!html.contains("javascript:"));
        assert!(html.contains("https://example.com"));
    }
}
