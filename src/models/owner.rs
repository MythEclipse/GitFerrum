use super::{Organization, User};

/// The account a repository belongs to: a user (personal repository) or an organization.
#[derive(Clone, Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Owner {
    User(User),
    Organization(Organization),
}

impl Owner {
    /// The URL segment of the owner: the username for users, the slug for organizations.
    pub fn username(&self) -> &str {
        match self {
            Self::User(user) => &user.username,
            Self::Organization(organization) => &organization.slug,
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::User(user) => &user.name,
            Self::Organization(organization) => &organization.name,
        }
    }

    pub fn is_organization(&self) -> bool {
        matches!(self, Self::Organization(_))
    }

    pub fn user(&self) -> Option<&User> {
        match self {
            Self::User(user) => Some(user),
            Self::Organization(_) => None,
        }
    }
}
