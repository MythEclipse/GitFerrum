use laravel::model::{BelongsTo, create, model};
use laravel::time::Timestamp;

use crate::models::User;

/// `follower_id` follows `followed_id`.
#[model]
pub struct Follow {
    pub id: u64,
    pub follower_id: u64,
    pub followed_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub follower: BelongsTo<User>,
    #[belongs_to]
    pub followed: BelongsTo<User>,
}

impl Follow {
    /// `follower_id` starts following `followed_id` unless they already are; returns whether a
    /// row was created.
    pub async fn follow(follower_id: u64, followed_id: u64) -> laravel::Result<bool> {
        if Follow::query()
            .filter(Follow::follower_id.eq(follower_id) & Follow::followed_id.eq(followed_id))
            .exists()
            .await?
        {
            return Ok(false);
        }
        create!(Follow {
            follower_id: follower_id,
            followed_id: followed_id,
        })
        .await?;

        Ok(true)
    }

    /// `follower_id` stops following `followed_id`.
    pub async fn unfollow(follower_id: u64, followed_id: u64) -> laravel::Result<()> {
        let rows = Follow::query()
            .filter(Follow::follower_id.eq(follower_id) & Follow::followed_id.eq(followed_id))
            .get()
            .await?;
        for row in rows {
            row.delete().await?;
        }

        Ok(())
    }

    pub async fn follower_count(user_id: u64) -> laravel::Result<u64> {
        Follow::query().filter(Follow::followed_id.eq(user_id)).count().await
    }

    pub async fn following_count(user_id: u64) -> laravel::Result<u64> {
        Follow::query().filter(Follow::follower_id.eq(user_id)).count().await
    }
}
