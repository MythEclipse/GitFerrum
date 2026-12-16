use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub username: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub two_factor_secret: Option<String>,
    pub two_factor_confirmed_at: Option<Timestamp>,
    pub is_admin: bool,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
    pub suspended_at: Option<Timestamp>,
    pub provider: Option<Provider>,
    pub provider_id: Option<String>,
    #[serde(skip)]
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Usernames appear directly in repository URLs and storage keys, so only lowercase ASCII
    /// names are accepted.
    pub fn is_valid_username(username: &str) -> bool {
        let mut chars = username.chars();
        let Some(first) = chars.next() else {
            return false;
        };

        first.is_ascii_lowercase()
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    }

    /// Whether the account was deleted: its profile, credentials and memberships are gone and the
    /// row survives only to keep old issues, pull requests and comments attributable.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended_at.is_some()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            username: fake.unique().user_name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            provider: None,
            provider_id: None,
            deleted_at: None,
            is_admin: false,
            bio: None,
            avatar_url: None,
            suspended_at: None,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(laravel::now()))
    }
}

impl From<&User> for laravel::mail::Address {
    fn from(user: &User) -> Self {
        laravel::mail::Address::new(&user.email).with_name(&user.name)
    }
}
