use std::path::Path;

use serde::Serialize;

use super::browse::{self, Lookup};
use super::engine;
use super::error::GitError;

/// Where a repository keeps its issue templates.
pub const TEMPLATE_DIR: &str = ".github/ISSUE_TEMPLATE";

/// An issue template read from `.github/ISSUE_TEMPLATE/*.md` on the default branch. Front
/// matter supplies `name` and an optional `title`; the rest of the file is the body.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueTemplate {
    /// File stem, used as the template's id.
    pub id: String,
    pub name: String,
    pub title: Option<String>,
    pub body: String,
}

/// Reads every Markdown issue template from the repository's default branch. A missing
/// repository, branch or template directory yields an empty list; other files are ignored.
pub fn issue_templates(
    root: &Path,
    owner_id: u64,
    repository_id: u64,
    default_branch: &str,
) -> Result<Vec<IssueTemplate>, GitError> {
    let repo = engine::open(root, owner_id, repository_id)?;
    let Some(commit) = engine::resolve_commit(&repo, &format!("refs/heads/{default_branch}"))? else {
        return Ok(Vec::new());
    };
    let Lookup::Directory(directory) = browse::lookup(&repo, commit, TEMPLATE_DIR)? else {
        return Ok(Vec::new());
    };
    let mut templates = Vec::new();
    for entry in directory.entries {
        if entry.kind != "file" || !entry.name.ends_with(".md") {
            continue;
        }
        let Some((_, bytes)) = browse::read_raw(&repo, commit, &entry.path)? else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        templates.push(parse(entry.name.trim_end_matches(".md"), &text));
    }
    templates.sort_by_key(|template| template.name.to_lowercase());

    Ok(templates)
}

/// Splits the optional `---` front matter from the body.
fn parse(stem: &str, text: &str) -> IssueTemplate {
    let mut name = stem.to_owned();
    let mut title = None;
    let mut body = text.to_owned();

    let normalized = text.replace("\r\n", "\n");
    if let Some(rest) = normalized.strip_prefix("---\n")
        && let Some(end) = rest.find("\n---")
    {
        for line in rest[..end].lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim().trim_matches('"').trim_matches('\'').trim();
            match key.trim() {
                "name" if !value.is_empty() => name = value.to_owned(),
                "title" if !value.is_empty() => title = Some(value.to_owned()),
                _ => {}
            }
        }
        body = rest[end + 4..].trim_start_matches('\n').to_owned();
    }

    IssueTemplate {
        id: stem.to_owned(),
        name,
        title,
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn front_matter_supplies_name_title_and_body() {
        let template = parse(
            "bug",
            "---\nname: Bug report\ntitle: '[Bug] '\nlabels: bug\n---\n\nWhat happened?\n",
        );
        assert_eq!(template.name, "Bug report");
        assert_eq!(template.title.as_deref(), Some("[Bug]"));
        assert_eq!(template.body, "What happened?\n");
    }

    #[test]
    fn plain_markdown_uses_the_file_stem_as_name() {
        let template = parse("feature", "Describe the feature.\n\nInclude screenshots.\n");
        assert_eq!(template.id, "feature");
        assert_eq!(template.name, "feature");
        assert_eq!(template.title, None);
        assert_eq!(template.body, "Describe the feature.\n\nInclude screenshots.\n");
    }
}
