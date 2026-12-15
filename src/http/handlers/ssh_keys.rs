use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{SshKey, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let keys = SshKey::query()
        .filter(SshKey::user_id.eq(user.id))
        .order_by(SshKey::created_at.desc())
        .order_by(SshKey::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Settings/SshKeys", props! { keys }))
}

#[laravel::input(fills = SshKey)]
#[validate(authenticated)]
pub struct StoreSshKey {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(16384))]
    pub public_key: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreSshKey>,
) -> laravel::Result<Redirect> {
    let key = match SshKey::parse_public_key(&form.public_key) {
        Ok(key) => key,
        Err(message) => invalid!(public_key => message),
    };

    if SshKey::query()
        .filter(SshKey::fingerprint.eq(&key.fingerprint))
        .exists()
        .await?
    {
        invalid!(public_key => "That SSH key is already registered.");
    }

    let normalized = form.public_key.trim().to_owned();

    create!(SshKey {
        user: &user,
        title: &form.title,
        fingerprint: key.fingerprint,
        public_key: normalized,
        last_used_at: None,
    })
    .await?;

    Ok(Redirect::back().with("status", "SSH key added."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, ssh_key: SshKey) -> laravel::Result<Redirect> {
    if ssh_key.user_id != user.id {
        laravel::abort!(404);
    }

    ssh_key.delete().await?;

    Ok(Redirect::back().with("status", "SSH key removed."))
}
