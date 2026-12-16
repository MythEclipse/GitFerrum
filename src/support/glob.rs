/// Case-sensitive glob match where `*` stands for any run of characters, used for branch
/// protection patterns such as `main` or `release/*`.
pub fn matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    let mut star: Option<usize> = None;
    let mut mark = 0;

    while t < text.len() {
        if p < pattern.len() && pattern[p] == text[t] {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            mark = t;
            p += 1;
        } else if let Some(position) = star {
            p = position + 1;
            mark += 1;
            t = mark;
        } else {
            return false;
        }
    }

    pattern[p..].iter().all(|character| *character == '*')
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn globs_match_branch_names() {
        assert!(matches("main", "main"));
        assert!(!matches("main", "maintenance"));
        assert!(matches("release/*", "release/1.0"));
        assert!(!matches("release/*", "release"));
        assert!(matches("*", "anything"));
        assert!(matches("feat*", "feature"));
        assert!(!matches("feat*", "bug"));
        assert!(matches("a*b*c", "axxbyyc"));
    }
}
