use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::models::User;

/// A hashed credential for HTTP Git and API access. Only the SHA-256 hash of the token is
/// stored; the plaintext is shown once when the token is created.
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub token_hash: String,
    pub token_prefix: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct NewToken {
    pub plaintext: String,
    pub hash: String,
    pub prefix: String,
}

const TOKEN_PREFIX: &str = "gfr_";

impl PersonalAccessToken {
    pub fn generate() -> NewToken {
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let plaintext = format!("{TOKEN_PREFIX}{}", hex::encode(bytes));

        NewToken {
            hash: Self::hash(&plaintext),
            prefix: plaintext.chars().take(TOKEN_PREFIX.len() + 8).collect(),
            plaintext,
        }
    }

    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }

    /// Finds the token matching `plaintext`, ignoring tokens that have expired.
    pub async fn find_valid(plaintext: &str) -> laravel::Result<Option<Self>> {
        if !plaintext.starts_with(TOKEN_PREFIX) {
            return Ok(None);
        }

        let token = Self::first_where(Self::token_hash.eq(Self::hash(plaintext))).await?;
        let now: Timestamp = laravel::now().into();

        Ok(token.filter(|token| token.expires_at.is_none_or(|expires| expires > now)))
    }

    pub async fn touch_last_used(mut self) -> laravel::Result<Self> {
        let now: Timestamp = laravel::now().into();
        update!(self {
            last_used_at: Some(now)
        })
        .await?;

        Ok(self)
    }
}

#[factory(PersonalAccessToken)]
pub struct PersonalAccessTokenFactory;

impl PersonalAccessTokenFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PersonalAccessToken> {
        let token = PersonalAccessToken::generate();

        create!(PersonalAccessToken {
            user: User::factory(),
            name: fake.sentence(),
            token_hash: token.hash,
            token_prefix: token.prefix,
            last_used_at: None,
            expires_at: None,
        })
    }
}
