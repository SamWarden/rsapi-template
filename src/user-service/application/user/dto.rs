use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::domain::{
    errors::{Error, Result},
    user::{NewUser, Status, User},
};

#[derive(Deserialize, ToSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum SortBy {
    Id,
    Email,
    Username,
    FirstName,
    LastName,
    Status,
    #[default]
    CreatedAt,
    UpdatedAt,
}

#[derive(Deserialize, ToSchema, Default)]
#[serde(rename_all = "lowercase")]
pub enum Order {
    Asc,
    #[default]
    Desc,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct Filters {
    #[serde(default)]
    #[param(required = false, explode)]
    pub user_id: Vec<Uuid>,
    #[serde(default)]
    #[param(required = false, explode)]
    pub status: Vec<Status>,
    #[serde(default = "default_limit")]
    #[param(required = false, minimum = 1, maximum = 100, default = 20)]
    pub limit: u64,
    #[serde(default)]
    #[param(required = false, default = 0)]
    pub offset: u64,
    #[serde(default)]
    #[param(required = false)]
    pub sort_by: SortBy,
    #[serde(default)]
    #[param(required = false)]
    pub order_by: Order,
}

impl Filters {
    pub fn validate_pagination(&self) -> Result<()> {
        if !(1..=100).contains(&self.limit) || self.offset > i64::MAX as u64 {
            return Err(Error::InvalidPagination);
        }
        Ok(())
    }
}

fn default_limit() -> u64 {
    20
}

#[derive(Serialize, ToSchema)]
pub struct Pagination {
    pub limit: u64,
    pub offset: u64,
    pub total: u64,
}

#[derive(Serialize, ToSchema)]
pub struct Page {
    pub data: Vec<User>,
    pub pagination: Pagination,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    #[schema(format = Email)]
    pub email: String,
    #[schema(min_length = 10, write_only)]
    pub password: String,
    #[schema(pattern = "^[A-Za-z0-9_]{5,}$")]
    pub username: String,
    pub first_name: String,
    pub last_name: Option<String>,
}

impl From<Registration> for NewUser {
    fn from(input: Registration) -> Self {
        Self {
            email: input.email,
            username: input.username,
            first_name: input.first_name,
            last_name: input.last_name,
            password: input.password,
        }
    }
}
