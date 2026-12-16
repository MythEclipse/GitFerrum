use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::audit;
use crate::models::{Organization, OrganizationInvitation, OrganizationMember, OrganizationRole, User};

#[derive(Serialize)]
pub struct InvitationRow {
    pub id: u64,
    pub username: String,
    pub role: OrganizationRole,
    pub role_label: String,
    pub invited_by: String,
}

#[derive(Serialize)]
pub struct MyInvitationRow {
    pub id: u64,
    pub organization_slug: String,
    pub organization_name: String,
    pub role_label: String,
    pub invited_by: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SendInvitation {
    #[transform(lowercase)]
    #[validate(required, max_length(39))]
    pub username: String,
    pub role: Option<OrganizationRole>,
}

/// `POST /organizations/{slug}/invitations`: owners invite an existing user; the invitation
/// waits for the invitee to accept or decline.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<SendInvitation>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    require_owner(&organization, &user).await?;
    let Some(invitee) = User::first_where(User::username.eq(&form.username)).await? else {
        invalid!(username => "No user has that username.");
    };
    if OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(invitee.id))
        .exists()
        .await?
    {
        invalid!(username => "That user is already a member.");
    }
    if OrganizationInvitation::query()
        .filter(
            OrganizationInvitation::organization_id.eq(organization.id)
                & OrganizationInvitation::user_id.eq(invitee.id),
        )
        .exists()
        .await?
    {
        invalid!(username => "That user already has a pending invitation.");
    }
    let role = form.role.unwrap_or(OrganizationRole::Member);
    create!(OrganizationInvitation {
        organization: &organization,
        user: &invitee,
        invited_by: &user,
        role,
    })
    .await?;
    audit::record(
        &user,
        "organization.invitation_sent",
        format!(
            "Invited {} to {} as {}",
            invitee.username,
            organization.slug,
            role.label()
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Invitation sent."))
}

/// `DELETE /organizations/{slug}/invitations/{invitation}`: owners revoke a pending invitation.
pub async fn revoke(
    Authenticated(user): Authenticated<User>,
    Params((slug, invitation)): Params<(String, u64)>,
) -> laravel::Result<Redirect> {
    let organization = find_organization(&slug).await?;
    require_owner(&organization, &user).await?;
    let Some(row) = OrganizationInvitation::query()
        .filter(OrganizationInvitation::id.eq(invitation) & OrganizationInvitation::organization_id.eq(organization.id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    row.delete().await?;
    audit::record(
        &user,
        "organization.invitation_revoked",
        format!("Revoked an invitation to {}", organization.slug),
    )
    .await?;

    Ok(Redirect::back().with("status", "Invitation revoked."))
}

/// `POST /invitations/{invitation}/accept`: the invitee joins the organization with the invited
/// role.
pub async fn accept(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<u64>,
) -> laravel::Result<Redirect> {
    let Some(row) = OrganizationInvitation::first_where(OrganizationInvitation::id.eq(invitation)).await? else {
        laravel::abort!(404);
    };
    if row.user_id != user.id {
        laravel::abort!(404);
    }
    let Some(organization) = Organization::first_where(Organization::id.eq(row.organization_id)).await? else {
        laravel::abort!(404);
    };
    if !OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(user.id))
        .exists()
        .await?
    {
        create!(OrganizationMember {
            organization: &organization,
            user: &user,
            role: row.role,
        })
        .await?;
    }
    let role = row.role;
    row.delete().await?;
    audit::record(
        &user,
        "organization.invitation_accepted",
        format!("{} joined {} as {}", user.username, organization.slug, role.label()),
    )
    .await?;

    Ok(Redirect::to(format!("/organizations/{}", organization.slug)).with("status", "Invitation accepted."))
}

/// `DELETE /invitations/{invitation}`: the invitee declines.
pub async fn decline(
    Authenticated(user): Authenticated<User>,
    Params(invitation): Params<u64>,
) -> laravel::Result<Redirect> {
    let Some(row) = OrganizationInvitation::first_where(OrganizationInvitation::id.eq(invitation)).await? else {
        laravel::abort!(404);
    };
    if row.user_id != user.id {
        laravel::abort!(404);
    }
    let Some(organization) = Organization::first_where(Organization::id.eq(row.organization_id)).await? else {
        laravel::abort!(404);
    };
    row.delete().await?;
    audit::record(
        &user,
        "organization.invitation_declined",
        format!("{} declined an invitation to {}", user.username, organization.slug),
    )
    .await?;

    Ok(Redirect::to("/organizations").with("status", "Invitation declined."))
}

/// Pending invitations for one organization, as shown to its owners.
pub async fn for_organization(organization: &Organization) -> laravel::Result<Vec<InvitationRow>> {
    let mut rows = Vec::new();
    for invitation in OrganizationInvitation::query()
        .filter(OrganizationInvitation::organization_id.eq(organization.id))
        .with(OrganizationInvitation::user)
        .with(OrganizationInvitation::invited_by)
        .order_by(OrganizationInvitation::id)
        .get()
        .await?
    {
        let user = invitation.user.try_loaded().expect("invitations load their user");
        let inviter = invitation
            .invited_by
            .try_loaded()
            .expect("invitations load their inviter");
        rows.push(InvitationRow {
            id: invitation.id,
            username: user.username.clone(),
            role: invitation.role,
            role_label: invitation.role.label().to_owned(),
            invited_by: inviter.username.clone(),
        });
    }

    Ok(rows)
}

/// Pending invitations addressed to `user`, across every organization.
pub async fn for_user(user: &User) -> laravel::Result<Vec<MyInvitationRow>> {
    let mut rows = Vec::new();
    for invitation in OrganizationInvitation::query()
        .filter(OrganizationInvitation::user_id.eq(user.id))
        .with(OrganizationInvitation::organization)
        .with(OrganizationInvitation::invited_by)
        .order_by(OrganizationInvitation::id)
        .get()
        .await?
    {
        let organization = invitation
            .organization
            .try_loaded()
            .expect("invitations load their organization");
        let inviter = invitation
            .invited_by
            .try_loaded()
            .expect("invitations load their inviter");
        rows.push(MyInvitationRow {
            id: invitation.id,
            organization_slug: organization.slug.clone(),
            organization_name: organization.name.clone(),
            role_label: invitation.role.label().to_owned(),
            invited_by: inviter.username.clone(),
        });
    }

    Ok(rows)
}

async fn find_organization(slug: &str) -> laravel::Result<Organization> {
    let Some(organization) = Organization::first_where(Organization::slug.eq(slug)).await? else {
        laravel::abort!(404);
    };

    Ok(organization)
}

async fn require_owner(organization: &Organization, user: &User) -> laravel::Result<()> {
    let is_owner = OrganizationMember::query()
        .filter(
            OrganizationMember::organization_id.eq(organization.id)
                & OrganizationMember::user_id.eq(user.id)
                & OrganizationMember::role.eq(OrganizationRole::Owner),
        )
        .exists()
        .await?;
    if !is_owner {
        laravel::abort!(403);
    }

    Ok(())
}
