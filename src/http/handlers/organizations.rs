use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::activity;
use crate::audit;
use crate::git::{blocking, engine, storage};
use crate::http::handlers::organization_invitations;
use crate::models::{
    Issue, IssueState, Organization, OrganizationMember, OrganizationRole, PullRequest, PullRequestState, Repository,
    Team, TeamMember, User, Visibility, slugify,
};

#[derive(Serialize)]
pub struct OrganizationRow {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub avatar_url: Option<String>,
}

impl From<&Organization> for OrganizationRow {
    fn from(organization: &Organization) -> Self {
        Self {
            slug: organization.slug.clone(),
            name: organization.name.clone(),
            description: organization.description.clone(),
            avatar_url: organization.avatar_url.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct MemberRow {
    pub id: u64,
    pub username: String,
    pub role: OrganizationRole,
    pub role_label: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveOrganization {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(max_length(255))]
    pub avatar_url: Option<String>,
}

#[derive(Serialize)]
pub struct OrganizationStats {
    pub members: u64,
    pub repositories: u64,
    pub teams: u64,
    pub open_issues: u64,
    pub open_pull_requests: u64,
}

#[derive(Serialize)]
pub struct OrganizationRepositoryRow {
    pub name: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    pub url: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddOrganizationMember {
    #[transform(lowercase)]
    #[validate(required, max_length(39))]
    pub username: String,
    pub role: Option<OrganizationRole>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangeOrganizationMemberRole {
    pub role: OrganizationRole,
}

/// `GET /organizations`: every organization, ordered by name.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let signed_in = viewer.is_some();
    let invitations = match viewer.as_ref() {
        Some(user) => organization_invitations::for_user(user).await?,
        None => Vec::new(),
    };
    let organizations: Vec<OrganizationRow> = Organization::query()
        .order_by(Organization::name)
        .get()
        .await?
        .iter()
        .map(OrganizationRow::from)
        .collect();

    Ok(inertia::render(
        "Organizations/Index",
        props! {
            organizations,
            invitations,
            signed_in,
        },
    ))
}

/// `GET /organizations/new`
pub async fn create(Authenticated(_user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render("Organizations/Create", props! {}))
}

/// `POST /organizations`: creates the organization with its creator as the first owner. The slug
/// is derived from the name and must not clash with another organization or with a username.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveOrganization>,
) -> laravel::Result<Redirect> {
    let slug = slugify(&form.name);
    if slug.is_empty() {
        invalid!(name => "Use letters or digits in the name.");
    }
    if Organization::query()
        .filter(Organization::slug.eq(&slug))
        .exists()
        .await?
    {
        invalid!(name => "An organization with that name already exists.");
    }
    if User::query().filter(User::username.eq(&slug)).exists().await? {
        invalid!(name => "That name is taken by a user account.");
    }
    let organization = create!(Organization {
        slug: slug.as_str(),
        name: form.name.as_str(),
        description: form.description.as_deref(),
        avatar_url: form.avatar_url.as_deref(),
    })
    .await?;
    create!(OrganizationMember {
        organization: &organization,
        user: &user,
        role: OrganizationRole::Owner,
    })
    .await?;
    audit::record(
        &user,
        "organization.created",
        format!("Organization {} ({})", organization.name, organization.slug),
    )
    .await?;

    Ok(Redirect::to(format!("/organizations/{}", organization.slug)).with("status", "Organization created."))
}

/// `GET /organizations/{slug}`
pub async fn show(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let organization = find(&slug).await?;
    let members = members_of(&organization).await?;
    let viewer = auth.user().await?;
    let viewer_role = match &viewer {
        Some(user) => membership(&organization.id, user.id).await?.map(|member| member.role),
        None => None,
    };
    let can_manage = viewer_role == Some(OrganizationRole::Owner);
    let mut repositories: Vec<OrganizationRepositoryRow> = Vec::new();
    let mut visible_ids: Vec<u64> = Vec::new();
    for repository in Repository::query()
        .filter(Repository::organization_id.eq(organization.id))
        .order_by(Repository::name)
        .get()
        .await?
    {
        if repository.can_read(viewer.as_ref()).await? {
            visible_ids.push(repository.id);
            repositories.push(OrganizationRepositoryRow {
                url: format!("/{}/{}", organization.slug, repository.name),
                name: repository.name.clone(),
                description: repository.description.clone(),
                visibility: repository.visibility,
            });
        }
    }
    let teams = Team::query()
        .filter(Team::organization_id.eq(organization.id))
        .count()
        .await?;
    let (open_issues, open_pull_requests) = if visible_ids.is_empty() {
        (0, 0)
    } else {
        (
            Issue::query()
                .filter(Issue::repository_id.is_in(&visible_ids) & Issue::state.eq(IssueState::Open))
                .count()
                .await?,
            PullRequest::query()
                .filter(PullRequest::repository_id.is_in(&visible_ids) & PullRequest::state.eq(PullRequestState::Open))
                .count()
                .await?,
        )
    };
    let stats = OrganizationStats {
        members: members.len() as u64,
        repositories: repositories.len() as u64,
        teams,
        open_issues,
        open_pull_requests,
    };
    let viewer_username = viewer.as_ref().map(|user| user.username.clone());
    let invitations = if can_manage {
        organization_invitations::for_organization(&organization).await?
    } else {
        Vec::new()
    };
    let activity = activity::organization_feed(&organization, viewer.as_ref(), 20).await?;

    Ok(inertia::render(
        "Organizations/Show",
        props! {
            organization => OrganizationRow::from(&organization),
            members,
            invitations,
            activity,
            repositories,
            stats,
            can_manage,
            viewer_role,
            viewer_username,
        },
    ))
}

/// `POST /organizations/{slug}/repositories`: owners create a repository owned by the
/// organization. The creator's storage namespace holds the bare repository; the organization
/// owns it through `organization_id`.
pub async fn create_repository(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<super::repositories::NewRepository>,
) -> laravel::Result<Redirect> {
    let organization = find(&slug).await?;
    manage(&organization, &user).await?;
    if form.name.ends_with(".git") {
        invalid!(name => "Repository names can't end with `.git`.");
    }
    if Repository::query()
        .filter(Repository::organization_id.eq(organization.id) & Repository::name.eq(&form.name))
        .exists()
        .await?
    {
        invalid!(name => "The organization already has a repository with that name.");
    }
    let repository = create!(Repository {
        owner: &user,
        organization: &organization,
        name: form.name.as_str(),
        description: form.description.as_deref(),
        visibility: form.visibility,
        default_branch: "main",
        archived_at: None,
        pushed_at: None,
    })
    .await?;
    let root = storage::root();
    let owner_id = user.id;
    let repository_id = repository.id;
    if let Err(error) = blocking(move || engine::init_bare(&root, owner_id, repository_id)).await {
        let _ = repository.delete().await;

        return Err(error.into());
    }
    audit::record(
        &user,
        "repository.created",
        format!("Created {}/{}", organization.slug, repository.name),
    )
    .await?;

    Ok(Redirect::to(format!("/{}/{}", organization.slug, repository.name)).with("status", "Repository created."))
}

/// `GET /organizations/{slug}/edit`
pub async fn edit(Authenticated(user): Authenticated<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let organization = find(&slug).await?;
    manage(&organization, &user).await?;

    Ok(inertia::render(
        "Organizations/Edit",
        props! {
            organization => OrganizationRow::from(&organization),
        },
    ))
}

/// `PUT /organizations/{slug}`: owners edit name, description and avatar; the slug stays fixed.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<SaveOrganization>,
) -> laravel::Result<Redirect> {
    let organization = find(&slug).await?;
    manage(&organization, &user).await?;
    let mut organization = organization;
    update!(organization {
        name: form.name.as_str(),
        description: form.description.as_deref(),
        avatar_url: form.avatar_url.as_deref(),
    })
    .await?;
    audit::record(
        &user,
        "organization.updated",
        format!("Organization {} ({})", organization.name, organization.slug),
    )
    .await?;

    Ok(Redirect::to(format!("/organizations/{}", organization.slug)).with("status", "Organization updated."))
}

/// `DELETE /organizations/{slug}`: owners delete the organization.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
) -> laravel::Result<Redirect> {
    let organization = find(&slug).await?;
    manage(&organization, &user).await?;
    if Repository::query()
        .filter(Repository::organization_id.eq(organization.id))
        .exists()
        .await?
    {
        invalid!(name => "Delete the organization's repositories first.");
    }
    let summary = format!("Organization {} ({})", organization.name, organization.slug);
    organization.delete().await?;
    audit::record(&user, "organization.deleted", summary).await?;

    Ok(Redirect::to("/organizations").with("status", "Organization deleted."))
}

/// `POST /organizations/{slug}/members`: owners add an existing user by username.
pub async fn add_member(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<AddOrganizationMember>,
) -> laravel::Result<Redirect> {
    let organization = find(&slug).await?;
    manage(&organization, &user).await?;
    let Some(member) = User::first_where(User::username.eq(&form.username)).await? else {
        invalid!(username => "No user has that username.");
    };
    if membership(&organization.id, member.id).await?.is_some() {
        invalid!(username => "That user is already a member.");
    }
    let role = form.role.unwrap_or(OrganizationRole::Member);
    create!(OrganizationMember {
        organization: &organization,
        user: &member,
        role,
    })
    .await?;
    audit::record(
        &user,
        "organization.member_added",
        format!("{} added {} as {}", user.username, member.username, role.label()),
    )
    .await?;

    Ok(Redirect::back().with("status", "Member added."))
}

/// `PUT /organizations/{slug}/members/{username}`: owners change a member's role; the last owner
/// cannot be demoted.
pub async fn update_member_role(
    Authenticated(user): Authenticated<User>,
    Params((slug, username)): Params<(String, String)>,
    Valid(form): Valid<ChangeOrganizationMemberRole>,
) -> laravel::Result<Redirect> {
    let organization = find(&slug).await?;
    manage(&organization, &user).await?;
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    let Some(member) = membership(&organization.id, target.id).await? else {
        laravel::abort!(404);
    };
    if member.role == OrganizationRole::Owner
        && form.role != OrganizationRole::Owner
        && owner_count(&organization).await? <= 1
    {
        invalid!(role => "An organization needs at least one owner.");
    }
    let mut member = member;
    update!(member { role: form.role }).await?;
    audit::record(
        &user,
        "organization.member_role_changed",
        format!(
            "{} is now {} of {}",
            target.username,
            form.role.label(),
            organization.slug
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Member role updated."))
}

/// `DELETE /organizations/{slug}/members/{username}`: owners remove members; a member may leave.
/// The last owner cannot be removed.
pub async fn remove_member(
    Authenticated(user): Authenticated<User>,
    Params((slug, username)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let organization = find(&slug).await?;
    let viewer_is_owner = membership(&organization.id, user.id)
        .await?
        .is_some_and(|member| member.role == OrganizationRole::Owner);
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    let Some(member) = membership(&organization.id, target.id).await? else {
        laravel::abort!(404);
    };
    if !viewer_is_owner && target.id != user.id {
        laravel::abort!(403);
    }
    if member.role == OrganizationRole::Owner && owner_count(&organization).await? <= 1 {
        invalid!(username => "An organization needs at least one owner.");
    }
    member.delete().await?;
    let team_ids: Vec<u64> = Team::query()
        .filter(Team::organization_id.eq(organization.id))
        .get()
        .await?
        .into_iter()
        .map(|team| team.id)
        .collect();
    if !team_ids.is_empty() {
        for team_member in TeamMember::query()
            .filter(TeamMember::user_id.eq(target.id) & TeamMember::team_id.is_in(&team_ids))
            .get()
            .await?
        {
            team_member.delete().await?;
        }
    }
    audit::record(
        &user,
        "organization.member_removed",
        format!(
            "{} removed {} from {}",
            user.username, target.username, organization.slug
        ),
    )
    .await?;

    if target.id == user.id {
        return Ok(
            Redirect::to(format!("/organizations/{}", organization.slug)).with("status", "You left the organization.")
        );
    }

    Ok(Redirect::back().with("status", "Member removed."))
}

async fn find(slug: &str) -> laravel::Result<Organization> {
    let Some(organization) = Organization::first_where(Organization::slug.eq(slug)).await? else {
        laravel::abort!(404);
    };

    Ok(organization)
}

async fn membership(organization_id: &u64, user_id: u64) -> laravel::Result<Option<OrganizationMember>> {
    OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization_id) & OrganizationMember::user_id.eq(user_id))
        .first()
        .await
}

async fn owner_count(organization: &Organization) -> laravel::Result<u64> {
    OrganizationMember::query()
        .filter(
            OrganizationMember::organization_id.eq(organization.id)
                & OrganizationMember::role.eq(OrganizationRole::Owner),
        )
        .count()
        .await
}

async fn members_of(organization: &Organization) -> laravel::Result<Vec<MemberRow>> {
    let rows = OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id))
        .with(OrganizationMember::user)
        .order_by(OrganizationMember::id)
        .get()
        .await?;
    let mut members: Vec<MemberRow> = rows
        .iter()
        .map(|member| {
            let user = member.user.try_loaded().expect("organization members load their user");
            MemberRow {
                id: member.id,
                username: user.username.clone(),
                role: member.role,
                role_label: member.role.label().to_owned(),
            }
        })
        .collect();
    members.sort_by(|left, right| {
        right
            .role
            .label()
            .cmp(left.role.label())
            .then_with(|| left.username.cmp(&right.username))
    });

    Ok(members)
}

/// The signed-in user must be an owner of the organization, or the request is a 403.
async fn manage(organization: &Organization, user: &User) -> laravel::Result<OrganizationMember> {
    match membership(&organization.id, user.id).await? {
        Some(member) if member.role == OrganizationRole::Owner => Ok(member),
        _ => {
            laravel::abort!(403);
        }
    }
}
