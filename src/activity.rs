use std::collections::{HashMap, HashSet};

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{
    Discussion, Issue, Organization, OrganizationMember, OrganizationRole, PullRequest, Release, Repository,
    RepositoryCollaborator, User, Visibility,
};

/// One entry of an activity feed, newest first.
#[derive(Clone, Serialize)]
pub struct ActivityItem {
    pub kind: &'static str,
    pub at: Timestamp,
    pub actor: String,
    pub action: &'static str,
    pub title: String,
    pub url: String,
    pub repository: String,
}

/// Ids of repositories `user` may see: every public repository plus the ones they own or
/// collaborate on. Without a user, only public repositories count.
pub async fn visible_repository_ids(user: Option<&User>) -> laravel::Result<HashSet<u64>> {
    let mut ids: HashSet<u64> = Repository::query()
        .filter(Repository::visibility.eq(Visibility::Public))
        .get()
        .await?
        .into_iter()
        .map(|repository| repository.id)
        .collect();
    if let Some(user) = user {
        for repository in Repository::query()
            .filter(Repository::owner_id.eq(user.id) & Repository::organization_id.is_null())
            .get()
            .await?
        {
            ids.insert(repository.id);
        }
        let owned_organizations: Vec<u64> = OrganizationMember::query()
            .filter(OrganizationMember::user_id.eq(user.id) & OrganizationMember::role.eq(OrganizationRole::Owner))
            .get()
            .await?
            .into_iter()
            .map(|member| member.organization_id)
            .collect();
        if !owned_organizations.is_empty() {
            for repository in Repository::query()
                .filter(Repository::organization_id.is_in(&owned_organizations))
                .get()
                .await?
            {
                ids.insert(repository.id);
            }
        }
        for collaborator in RepositoryCollaborator::query()
            .filter(RepositoryCollaborator::user_id.eq(user.id))
            .get()
            .await?
        {
            ids.insert(collaborator.repository_id);
        }
    }

    Ok(ids)
}

/// Recent activity in every repository `user` can see.
pub async fn dashboard_feed(user: &User, limit: usize) -> laravel::Result<Vec<ActivityItem>> {
    let ids = visible_repository_ids(Some(user)).await?;

    collect(&ids, None, limit).await
}

/// Recent activity across the repositories owned by `organization`, restricted to the ones
/// `viewer` can read (public repositories and private ones the viewer has access to).
pub async fn organization_feed(
    organization: &crate::models::Organization,
    viewer: Option<&User>,
    limit: usize,
) -> laravel::Result<Vec<ActivityItem>> {
    let mut ids: HashSet<u64> = HashSet::new();
    for repository in Repository::query()
        .filter(Repository::organization_id.eq(organization.id))
        .get()
        .await?
    {
        if repository.can_read(viewer).await? {
            ids.insert(repository.id);
        }
    }

    collect(&ids, None, limit).await
}

/// Public activity of `target`, restricted to repositories `viewer` can see.
pub async fn user_feed(viewer: Option<&User>, target: &User, limit: usize) -> laravel::Result<Vec<ActivityItem>> {
    let ids = visible_repository_ids(viewer).await?;

    collect(&ids, Some(target.id), limit).await
}

/// Builds the feed from repositories created, issues, pull requests (opened and merged), releases
/// and discussions. With `actor`, only that user's actions are included.
async fn collect(visible: &HashSet<u64>, actor: Option<u64>, limit: usize) -> laravel::Result<Vec<ActivityItem>> {
    if visible.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let ids: Vec<u64> = visible.iter().copied().collect();
    let rows: Vec<Repository> = Repository::query()
        .filter(Repository::id.is_in(&ids))
        .with(Repository::owner)
        .get()
        .await?;
    let mut organization_slugs: HashMap<u64, String> = HashMap::new();
    let organization_ids: Vec<u64> = rows
        .iter()
        .filter_map(|repository| repository.organization_id)
        .collect();
    if !organization_ids.is_empty() {
        for organization in Organization::query()
            .filter(Organization::id.is_in(&organization_ids))
            .get()
            .await?
        {
            organization_slugs.insert(organization.id, organization.slug.clone());
        }
    }
    let names: HashMap<u64, String> = rows
        .iter()
        .map(|repository| {
            let prefix = match repository.organization_id {
                Some(organization_id) => organization_slugs.get(&organization_id).cloned().unwrap_or_default(),
                None => repository
                    .owner
                    .try_loaded()
                    .expect("repositories load their owner")
                    .username
                    .clone(),
            };
            (repository.id, format!("{prefix}/{}", repository.name))
        })
        .collect();
    let fetch = limit as u64;
    let mut items: Vec<ActivityItem> = Vec::new();

    // Repositories created: in the personal feed only the user's own; on the dashboard every
    // visible one.
    let mut created = Repository::query()
        .filter(Repository::id.is_in(&ids))
        .with(Repository::owner)
        .order_by(Repository::created_at.desc())
        .limit(fetch)
        .get()
        .await?;
    if let Some(actor_id) = actor {
        created.retain(|repository| repository.owner_id == actor_id);
    }
    for repository in created {
        let owner = repository.owner.try_loaded().expect("repositories load their owner");
        let Some(full_name) = names.get(&repository.id).cloned() else {
            continue;
        };
        items.push(ActivityItem {
            kind: "repository",
            at: repository.created_at,
            actor: owner.username.clone(),
            action: "created repository",
            url: format!("/{full_name}"),
            title: repository.name.clone(),
            repository: full_name,
        });
    }

    let mut issue_query = Issue::query()
        .filter(Issue::repository_id.is_in(&ids))
        .with(Issue::author)
        .order_by(Issue::created_at.desc())
        .limit(fetch);
    if let Some(actor_id) = actor {
        issue_query = issue_query.filter(Issue::author_id.eq(actor_id));
    }
    for issue in issue_query.get().await? {
        let Some(repository) = names.get(&issue.repository_id) else {
            continue;
        };
        let author = issue.author.try_loaded().expect("issues load their author");
        items.push(ActivityItem {
            kind: "issue",
            at: issue.created_at,
            actor: author.username.clone(),
            action: "opened issue",
            url: format!("/{repository}/issues/{}", issue.number),
            title: format!("#{} {}", issue.number, issue.title),
            repository: repository.clone(),
        });
    }

    let mut pull_query = PullRequest::query()
        .filter(PullRequest::repository_id.is_in(&ids))
        .with(PullRequest::author)
        .order_by(PullRequest::created_at.desc())
        .limit(fetch);
    if let Some(actor_id) = actor {
        pull_query = pull_query.filter(PullRequest::author_id.eq(actor_id));
    }
    for pull in pull_query.get().await? {
        let Some(repository) = names.get(&pull.repository_id) else {
            continue;
        };
        let author = pull.author.try_loaded().expect("pull requests load their author");
        items.push(ActivityItem {
            kind: "pull_request",
            at: pull.created_at,
            actor: author.username.clone(),
            action: "opened pull request",
            url: format!("/{repository}/pulls/{}", pull.number),
            title: format!("#{} {}", pull.number, pull.title),
            repository: repository.clone(),
        });
    }

    let mut merged_query = PullRequest::query()
        .filter(PullRequest::repository_id.is_in(&ids) & PullRequest::merged_at.is_not_null())
        .with(PullRequest::merged_by)
        .order_by(PullRequest::merged_at.desc())
        .limit(fetch);
    if let Some(actor_id) = actor {
        merged_query = merged_query.filter(PullRequest::merged_by_id.eq(actor_id));
    }
    for pull in merged_query.get().await? {
        let Some(repository) = names.get(&pull.repository_id) else {
            continue;
        };
        let Some(at) = pull.merged_at else {
            continue;
        };
        let Some(merger) = pull.merged_by.try_loaded().and_then(|user| user.as_ref()) else {
            continue;
        };
        items.push(ActivityItem {
            kind: "pull_request_merged",
            at,
            actor: merger.username.clone(),
            action: "merged pull request",
            url: format!("/{repository}/pulls/{}", pull.number),
            title: format!("#{} {}", pull.number, pull.title),
            repository: repository.clone(),
        });
    }

    let mut release_query = Release::query()
        .filter(Release::repository_id.is_in(&ids) & Release::published_at.is_not_null() & Release::draft.eq(false))
        .with(Release::author)
        .order_by(Release::published_at.desc())
        .limit(fetch);
    if let Some(actor_id) = actor {
        release_query = release_query.filter(Release::author_id.eq(actor_id));
    }
    for release in release_query.get().await? {
        let Some(repository) = names.get(&release.repository_id) else {
            continue;
        };
        let Some(at) = release.published_at else {
            continue;
        };
        let author = release.author.try_loaded().expect("releases load their author");
        items.push(ActivityItem {
            kind: "release",
            at,
            actor: author.username.clone(),
            action: "published release",
            url: format!("/{repository}/releases/{}", release.id),
            title: release.name.clone(),
            repository: repository.clone(),
        });
    }

    let mut discussion_query = Discussion::query()
        .filter(Discussion::repository_id.is_in(&ids))
        .with(Discussion::author)
        .order_by(Discussion::created_at.desc())
        .limit(fetch);
    if let Some(actor_id) = actor {
        discussion_query = discussion_query.filter(Discussion::author_id.eq(actor_id));
    }
    for discussion in discussion_query.get().await? {
        let Some(repository) = names.get(&discussion.repository_id) else {
            continue;
        };
        let author = discussion.author.try_loaded().expect("discussions load their author");
        items.push(ActivityItem {
            kind: "discussion",
            at: discussion.created_at,
            actor: author.username.clone(),
            action: "started discussion",
            url: format!("/{repository}/discussions/{}", discussion.number),
            title: format!("#{} {}", discussion.number, discussion.title),
            repository: repository.clone(),
        });
    }

    items.sort_by_key(|item| std::cmp::Reverse(item.at));
    items.truncate(limit);

    Ok(items)
}
