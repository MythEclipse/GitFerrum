use std::collections::HashMap;

use crate::models::{Issue, Owner, PullRequest, Repository, User};
use crate::support::markdown;
use crate::support::mentions;

/// Link targets for the `@name` mentions and `#123` references found in a set of Markdown
/// sources (an issue or pull request body and its comments). Built once per page so each
/// username and number is looked up once.
pub struct References {
    mention_hrefs: HashMap<String, String>,
    reference_hrefs: HashMap<i64, String>,
}

impl References {
    pub async fn build(owner: &Owner, repository: &Repository, sources: &[&str]) -> laravel::Result<Self> {
        let mut mention_hrefs = HashMap::new();
        for source in sources {
            for name in mentions::usernames(source) {
                if mention_hrefs.contains_key(&name) {
                    continue;
                }
                if let Some(user) = User::first_where(User::username.eq(&name)).await? {
                    mention_hrefs.insert(name, format!("/users/{}", user.username));
                }
            }
        }

        let mut reference_hrefs = HashMap::new();
        for source in sources {
            for number in mentions::numbers(source) {
                if reference_hrefs.contains_key(&number) {
                    continue;
                }
                let is_issue = Issue::query()
                    .filter(Issue::repository_id.eq(repository.id) & Issue::number.eq(number))
                    .exists()
                    .await?;
                let section = if is_issue {
                    "issues"
                } else {
                    let is_pull = PullRequest::query()
                        .filter(PullRequest::repository_id.eq(repository.id) & PullRequest::number.eq(number))
                        .exists()
                        .await?;
                    if !is_pull {
                        continue;
                    }
                    "pulls"
                };
                reference_hrefs.insert(
                    number,
                    format!("/{}/{}/{section}/{number}", owner.username(), repository.name),
                );
            }
        }

        Ok(Self {
            mention_hrefs,
            reference_hrefs,
        })
    }

    /// Renders `source` with mentions and references linked where they resolve.
    pub fn render(&self, source: &str) -> String {
        markdown::render_linked(source, &|name| self.mention_hrefs.get(name).cloned(), &|number| {
            self.reference_hrefs.get(&number).cloned()
        })
    }
}
