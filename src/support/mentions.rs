use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

const USERNAME_MIN: usize = 3;
const USERNAME_MAX: usize = 39;

/// Something a comment body can point at: a `@username` mention or a `#123` reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token {
    Mention(String),
    Reference(i64),
}

/// Usernames mentioned as `@name` in plain text (outside code blocks and inline code).
pub fn usernames(source: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    scan_text(source, |text| {
        for token in tokens_in_text(text) {
            if let Token::Mention(name) = token
                && !names.contains(&name)
            {
                names.push(name);
            }
        }
    });

    names
}

/// Numbers referenced as `#123` in plain text (outside code).
pub fn numbers(source: &str) -> Vec<i64> {
    let mut numbers: Vec<i64> = Vec::new();
    scan_text(source, |text| {
        for token in tokens_in_text(text) {
            if let Token::Reference(number) = token
                && !numbers.contains(&number)
            {
                numbers.push(number);
            }
        }
    });

    numbers
}

/// If a mention or reference starts at byte `index` of `text`, returns the token and the byte
/// index just past it.
pub fn token_at(text: &str, index: usize) -> Option<(Token, usize)> {
    let bytes = text.as_bytes();
    if index >= bytes.len() || !starts_token(bytes, index) {
        return None;
    }
    match bytes[index] {
        b'@' => {
            let start = index + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'-' || bytes[end] == b'_')
            {
                end += 1;
            }
            let candidate = &text[start..end];
            if valid_username(candidate) {
                Some((Token::Mention(candidate.to_owned()), end))
            } else {
                None
            }
        }
        b'#' => {
            let start = index + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() && end - start < 10 {
                end += 1;
            }
            if end > start && (end == bytes.len() || !bytes[end].is_ascii_alphanumeric()) {
                split_number(text, start, end).map(|number| (Token::Reference(number), end))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn split_number(text: &str, start: usize, end: usize) -> Option<i64> {
    let number = text[start..end].parse::<i64>().ok()?;
    (number > 0).then_some(number)
}

fn tokens_in_text(text: &str) -> Vec<Token> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        match token_at(text, index) {
            Some((token, end)) => {
                tokens.push(token);
                index = end;
            }
            None => index += 1,
        }
    }

    tokens
}

/// Runs `visit` over every plain-text piece of the Markdown, skipping code blocks and code spans.
fn scan_text(source: &str, mut visit: impl FnMut(&str)) {
    let mut in_code = 0usize;
    for event in Parser::new_ext(source, Options::empty()) {
        match event {
            Event::Start(Tag::CodeBlock(_)) => in_code += 1,
            Event::End(TagEnd::CodeBlock) => in_code = in_code.saturating_sub(1),
            Event::Text(text) if in_code == 0 => visit(&text),
            _ => {}
        }
    }
}

/// A username as registration allows it: 3 to 39 characters, starting with a lowercase letter or
/// digit, then lowercase letters, digits, `_` or `-`.
pub fn valid_username(name: &str) -> bool {
    (USERNAME_MIN..=USERNAME_MAX).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// `@` and `#` only start a token at the beginning of the text or after a character that can't
/// be part of an email address or word (`a@b.com`, `C#`).
fn starts_token(bytes: &[u8], index: usize) -> bool {
    index == 0 || !(bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_' || bytes[index - 1] == b'@')
}

#[cfg(test)]
mod tests {
    use super::{numbers, usernames};

    #[test]
    fn usernames_skip_emails_and_code() {
        assert_eq!(
            usernames("thanks @ada and @grace_hopper-2, mail dev@example.com"),
            vec!["ada".to_owned(), "grace_hopper-2".to_owned()]
        );
        assert!(usernames("`@ada` and\n\n```\n@grace\n```\n").is_empty());
        assert!(usernames("@-bad @al @ good").is_empty());
    }

    #[test]
    fn numbers_need_a_positive_value_and_a_boundary() {
        assert_eq!(numbers("see #12 and #7, C#9 stays"), vec![12, 7]);
        assert!(numbers("`#12` and #0 and #x").is_empty());
        assert_eq!(numbers("(#3)"), vec![3]);
    }
}
