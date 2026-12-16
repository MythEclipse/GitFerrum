use laravel::model::{create, update};

use crate::models::Setting;

/// Whether new accounts can register. On when the setting is absent.
pub const REGISTRATION_ENABLED: &str = "registration_enabled";
/// Whether non-admin requests are answered with a maintenance page. Off when absent.
pub const MAINTENANCE_MODE: &str = "maintenance_mode";

pub async fn get(key: &str) -> laravel::Result<Option<String>> {
    Ok(Setting::first_where(Setting::key.eq(key))
        .await?
        .map(|setting| setting.value))
}

/// Reads a boolean setting stored as `"1"` or `"0"`, falling back to `default` when absent.
pub async fn get_bool(key: &str, default: bool) -> laravel::Result<bool> {
    Ok(match get(key).await? {
        Some(value) => value == "1",
        None => default,
    })
}

/// Stores a boolean setting as `"1"` or `"0"`, replacing the previous value.
pub async fn set(key: &str, value: bool) -> laravel::Result<()> {
    let text = if value { "1" } else { "0" };
    match Setting::first_where(Setting::key.eq(key)).await? {
        Some(mut row) => update!(row { value: text.to_owned() }).await?,
        None => {
            create!(Setting { key: key, value: text }).await?;
        }
    }

    Ok(())
}

/// The settings shown on the admin settings page.
pub struct SiteSettings {
    pub registration_enabled: bool,
    pub maintenance_mode: bool,
}

pub async fn snapshot() -> laravel::Result<SiteSettings> {
    Ok(SiteSettings {
        registration_enabled: get_bool(REGISTRATION_ENABLED, true).await?,
        maintenance_mode: get_bool(MAINTENANCE_MODE, false).await?,
    })
}
