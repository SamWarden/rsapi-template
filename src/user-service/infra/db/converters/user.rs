use crate::{
    application::user::dto::SortBy,
    domain::{
        errors::{Error, Result},
        user::{Status, User},
    },
    infra::db::schema::user::{ActiveModel, Column, Profile},
};
use sea_orm::Set;

pub(in crate::infra::db) fn status(value: Status) -> &'static str {
    match value {
        Status::Active => "active",
        Status::Inactive => "inactive",
    }
}

pub(in crate::infra::db) fn profile_changes(user: &User) -> ActiveModel {
    ActiveModel {
        id: Set(user.id),
        username: Set(user.username.clone()),
        first_name: Set(user.first_name.clone()),
        last_name: Set(user.last_name.clone()),
        status: Set(status(user.status).to_owned()),
        updated_at: Set(user.updated_at),
        ..Default::default()
    }
}

impl TryFrom<Profile> for User {
    type Error = Error;

    fn try_from(row: Profile) -> Result<Self> {
        Ok(Self {
            id: row.id,
            email: row.email,
            username: row.username,
            first_name: row.first_name,
            last_name: row.last_name,
            created_at: row.created_at,
            updated_at: row.updated_at,
            status: match row.status.as_str() {
                "active" => Status::Active,
                "inactive" => Status::Inactive,
                _ => return Err(anyhow::anyhow!("Unknown user status: {}", row.status).into()),
            },
        })
    }
}

impl From<SortBy> for Column {
    fn from(value: SortBy) -> Self {
        match value {
            SortBy::Id => Column::Id,
            SortBy::Email => Column::Email,
            SortBy::Username => Column::Username,
            SortBy::FirstName => Column::FirstName,
            SortBy::LastName => Column::LastName,
            SortBy::Status => Column::Status,
            SortBy::CreatedAt => Column::CreatedAt,
            SortBy::UpdatedAt => Column::UpdatedAt,
        }
    }
}
