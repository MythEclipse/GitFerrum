use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::audit;
use crate::http::handlers::organizations::OrganizationRow;
use crate::models::{
    CollaboratorRole, Organization, OrganizationMember, OrganizationRole, Repository, Team, TeamMember, TeamRepository,
    TeamRole, User, slugify,
};

#[derive(Serialize)]
pub struct TeamRow {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub member_count: u64,
}

#[derive(Serialize)]
pub struct TeamMemberRow {
    pub id: u64,
    pub username: String,
    pub role: TeamRole,
    pub role_label: String,
}

#[derive(Serialize)]
pub struct TeamRepositoryRow {
    pub id: u64,
    pub name: String,
    pub role: CollaboratorRole,
    pub role_label: String,
    pub url: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveTeam {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveTeamMember {
    #[transform(lowercase)]
    #[validate(required, max_length(39))]
    pub username: String,
    pub role: Option<TeamRole>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangeTeamMemberRole {
    pub role: TeamRole,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GrantTeamRepository {
    #[validate(required, max_length(100))]
    pub repository: String,
    pub role: CollaboratorRole,
}

/// `GET /organizations/{slug}/teams`: public team list with member counts.
pub async fn index(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let organization = find_organization(&slug).await?;
    let viewer = auth.user().await?;
    let can_manage = org_role(&organization, viewer.as_ref()).await? == Some(OrganizationRole::Owner);
    let mut teams: Vec<TeamRow> = Vec::new();
    for team in Team::query()
        .filter(Team::organization_id.eq(organization.id))
        .order_by(Team::name)
        .get()
        .await?
    {
        let member_count = TeamMember::query()
            .filter(TeamMember::team_id.eq(team.id))
            .count()
            .await?;
        teams.push(TeamRow {
            slug: team.slug,
            name: team.name,
            description: team.description,
            member_count,
        });
    }

    Ok(inertia::render(
        "Organizations/Teams",
        props! {
            organization => OrganizationRow::from(&organization),
            teams,
            can_manage,
        },
    ))
}

/// `POST /organizations/{slug}/teams`: organization owners create a team; the creator joins it
/// as a maintainer.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<SaveTeam>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    require_owner(&organization, &user).await?;
    let team_slug = slugify(&form.name);
    if team_slug.is_empty() {
        invalid!(name => "Use letters or digits in the team name.");
    }
    if Team::query()
        .filter(Team::organization_id.eq(organization.id) & Team::slug.eq(&team_slug))
        .exists()
        .await?
    {
        invalid!(name => "A team with that name already exists.");
    }
    let team = create!(Team {
        organization: &organization,
        slug: team_slug.as_str(),
        name: form.name.as_str(),
        description: form.description.as_deref(),
    })
    .await?;
    create!(TeamMember {
        team: &team,
        user: &user,
        role: TeamRole::Maintainer,
    })
    .await?;
    audit::record(
        &user,
        "team.created",
        format!("Team {} in {}", team.name, organization.slug),
    )
    .await?;

    Ok(
        Redirect::to(format!("/organizations/{}/teams/{}", organization.slug, team.slug))
            .with("status", "Team created."),
    )
}

/// `GET /organizations/{slug}/teams/{team}`
pub async fn show(auth: Auth<User>, Params((slug, team)): Params<(String, String)>) -> laravel::Result<Page> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    let viewer = auth.user().await?;
    let is_owner = org_role(&organization, viewer.as_ref()).await? == Some(OrganizationRole::Owner);
    let team_role = match viewer.as_ref() {
        Some(user) => team_role(&team, user).await?,
        None => None,
    };
    let can_manage = is_owner || team_role == Some(TeamRole::Maintainer);
    let viewer_username = viewer.as_ref().map(|user| user.username.clone());

    let mut members: Vec<TeamMemberRow> = Vec::new();
    for member in TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id))
        .with(TeamMember::user)
        .order_by(TeamMember::id)
        .get()
        .await?
    {
        let user = member.user.try_loaded().expect("team members load their user");
        members.push(TeamMemberRow {
            id: member.id,
            username: user.username.clone(),
            role: member.role,
            role_label: member.role.label().to_owned(),
        });
    }
    members.sort_by(|left, right| {
        right
            .role
            .label()
            .cmp(left.role.label())
            .then_with(|| left.username.cmp(&right.username))
    });

    let mut repositories: Vec<TeamRepositoryRow> = Vec::new();
    for grant in TeamRepository::query()
        .filter(TeamRepository::team_id.eq(team.id))
        .with(TeamRepository::repository)
        .order_by(TeamRepository::id)
        .get()
        .await?
    {
        let Some(repository) = grant.repository.try_loaded() else {
            continue;
        };
        repositories.push(TeamRepositoryRow {
            id: grant.id,
            url: format!("/{}/{}", organization.slug, repository.name),
            name: repository.name.clone(),
            role: grant.role,
            role_label: grant.role.label().to_owned(),
        });
    }
    let organization_repositories: Vec<String> = Repository::query()
        .filter(Repository::organization_id.eq(organization.id))
        .order_by(Repository::name)
        .get()
        .await?
        .into_iter()
        .map(|repository| repository.name)
        .collect();

    Ok(inertia::render(
        "Organizations/TeamShow",
        props! {
            organization => OrganizationRow::from(&organization),
            team => TeamRow {
                slug: team.slug.clone(),
                name: team.name.clone(),
                description: team.description.clone(),
                member_count: members.len() as u64,
            },
            members,
            repositories,
            organization_repositories,
            can_manage,
            is_owner,
            viewer_username,
        },
    ))
}

/// `PUT /organizations/{slug}/teams/{team}`: owners and team maintainers edit name and
/// description; the slug stays fixed.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((slug, team)): Params<(String, String)>,
    Valid(form): Valid<SaveTeam>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    require_manage(&organization, &team, &user).await?;
    let mut team = team;
    update!(team {
        name: form.name.as_str(),
        description: form.description.as_deref(),
    })
    .await?;
    audit::record(
        &user,
        "team.updated",
        format!("Team {} in {}", team.name, organization.slug),
    )
    .await?;

    Ok(
        Redirect::to(format!("/organizations/{}/teams/{}", organization.slug, team.slug))
            .with("status", "Team updated."),
    )
}

/// `DELETE /organizations/{slug}/teams/{team}`: organization owners delete a team with its
/// memberships and repository grants.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((slug, team)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    require_owner(&organization, &user).await?;
    let summary = format!("Team {} in {}", team.name, organization.slug);
    team.delete().await?;
    audit::record(&user, "team.deleted", summary).await?;

    Ok(Redirect::to(format!("/organizations/{}/teams", organization.slug)).with("status", "Team deleted."))
}

/// `POST /organizations/{slug}/teams/{team}/members`: owners and team maintainers add an
/// organization member to the team.
pub async fn add_member(
    Authenticated(user): Authenticated<User>,
    Params((slug, team)): Params<(String, String)>,
    Valid(form): Valid<SaveTeamMember>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    require_manage(&organization, &team, &user).await?;
    let Some(member) = User::first_where(User::username.eq(&form.username)).await? else {
        invalid!(username => "No user has that username.");
    };
    if org_role(&organization, Some(&member)).await?.is_none() {
        invalid!(username => "That user is not an organization member.");
    }
    if team_role(&team, &member).await?.is_some() {
        invalid!(username => "That user is already on the team.");
    }
    let role = form.role.unwrap_or(TeamRole::Member);
    create!(TeamMember {
        team: &team,
        user: &member,
        role,
    })
    .await?;
    audit::record(
        &user,
        "team.member_added",
        format!(
            "{} added {} to team {} as {}",
            user.username,
            member.username,
            team.slug,
            role.label()
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Team member added."))
}

/// `PUT /organizations/{slug}/teams/{team}/members/{username}`
pub async fn update_member_role(
    Authenticated(user): Authenticated<User>,
    Params((slug, team, username)): Params<(String, String, String)>,
    Valid(form): Valid<ChangeTeamMemberRole>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    require_manage(&organization, &team, &user).await?;
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    let Some(member) = team_member(&team, &target).await? else {
        laravel::abort!(404);
    };
    let mut member = member;
    update!(member { role: form.role }).await?;
    audit::record(
        &user,
        "team.member_role_changed",
        format!("{} is now {} of team {}", target.username, form.role.label(), team.slug),
    )
    .await?;

    Ok(Redirect::back().with("status", "Team member role updated."))
}

/// `DELETE /organizations/{slug}/teams/{team}/members/{username}`: managers remove members; a
/// member may leave the team.
pub async fn remove_member(
    Authenticated(user): Authenticated<User>,
    Params((slug, team, username)): Params<(String, String, String)>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    let can_manage = can_manage(&organization, &team, &user).await?;
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    let Some(member) = team_member(&team, &target).await? else {
        laravel::abort!(404);
    };
    if !can_manage && target.id != user.id {
        laravel::abort!(403);
    }
    member.delete().await?;
    audit::record(
        &user,
        "team.member_removed",
        format!("{} removed {} from team {}", user.username, target.username, team.slug),
    )
    .await?;
    if target.id == user.id {
        return Ok(
            Redirect::to(format!("/organizations/{}/teams", organization.slug)).with("status", "You left the team.")
        );
    }

    Ok(Redirect::back().with("status", "Team member removed."))
}

/// `POST /organizations/{slug}/teams/{team}/repositories`: organization owners grant the team a
/// role on one organization repository (an existing grant is updated).
pub async fn grant_repository(
    Authenticated(user): Authenticated<User>,
    Params((slug, team)): Params<(String, String)>,
    Valid(form): Valid<GrantTeamRepository>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    require_owner(&organization, &user).await?;
    let Some(repository) = Repository::query()
        .filter(Repository::organization_id.eq(organization.id) & Repository::name.eq(&form.repository))
        .first()
        .await?
    else {
        invalid!(repository => "No organization repository has that name.");
    };
    let existing = TeamRepository::query()
        .filter(TeamRepository::team_id.eq(team.id) & TeamRepository::repository_id.eq(repository.id))
        .first()
        .await?;
    match existing {
        Some(mut grant) => update!(grant { role: form.role }).await?,
        None => {
            create!(TeamRepository {
                team: &team,
                repository: &repository,
                role: form.role,
            })
            .await?;
        }
    }
    audit::record(
        &user,
        "team.repository_granted",
        format!(
            "Team {} has {} on {}/{}",
            team.slug,
            form.role.label(),
            organization.slug,
            repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Repository access saved."))
}

/// `DELETE /organizations/{slug}/teams/{team}/repositories/{repository}`
pub async fn revoke_repository(
    Authenticated(user): Authenticated<User>,
    Params((slug, team, repository)): Params<(String, String, String)>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    let team = find_team(&organization, &team).await?;
    require_owner(&organization, &user).await?;
    let Some(repository) = Repository::query()
        .filter(Repository::organization_id.eq(organization.id) & Repository::name.eq(&repository))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    let Some(grant) = TeamRepository::query()
        .filter(TeamRepository::team_id.eq(team.id) & TeamRepository::repository_id.eq(repository.id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    grant.delete().await?;
    audit::record(
        &user,
        "team.repository_revoked",
        format!(
            "Team {} lost access to {}/{}",
            team.slug, organization.slug, repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Repository access removed."))
}

async fn find_organization(slug: &str) -> laravel::Result<Organization> {
    let Some(organization) = Organization::first_where(Organization::slug.eq(slug)).await? else {
        laravel::abort!(404);
    };

    Ok(organization)
}

async fn find_team(organization: &Organization, slug: &str) -> laravel::Result<Team> {
    let Some(team) = Team::first_where(Team::organization_id.eq(organization.id) & Team::slug.eq(slug)).await? else {
        laravel::abort!(404);
    };

    Ok(team)
}

async fn org_role(organization: &Organization, user: Option<&User>) -> laravel::Result<Option<OrganizationRole>> {
    let Some(user) = user else {
        return Ok(None);
    };
    let Some(member) = OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(user.id))
        .first()
        .await?
    else {
        return Ok(None);
    };

    Ok(Some(member.role))
}

async fn team_role(team: &Team, user: &User) -> laravel::Result<Option<TeamRole>> {
    Ok(team_member(team, user).await?.map(|member| member.role))
}

async fn team_member(team: &Team, user: &User) -> laravel::Result<Option<TeamMember>> {
    TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(user.id))
        .first()
        .await
}

async fn require_owner(organization: &Organization, user: &User) -> laravel::Result<()> {
    if org_role(organization, Some(user)).await? != Some(OrganizationRole::Owner) {
        laravel::abort!(403);
    }

    Ok(())
}

async fn can_manage(organization: &Organization, team: &Team, user: &User) -> laravel::Result<bool> {
    if org_role(organization, Some(user)).await? == Some(OrganizationRole::Owner) {
        return Ok(true);
    }

    Ok(team_role(team, user).await? == Some(TeamRole::Maintainer))
}

async fn require_manage(organization: &Organization, team: &Team, user: &User) -> laravel::Result<()> {
    if !can_manage(organization, team, user).await? {
        laravel::abort!(403);
    }

    Ok(())
}
