use super::{Status, User, UserRepo};
use crate::domain::errors::{Error, Result};
use time::OffsetDateTime;
use uuid::Uuid;

pub struct NewUser {
    pub email: String,
    pub username: String,
    pub first_name: String,
    pub last_name: Option<String>,
    pub password_hash: String,
}

pub struct ProfileUpdate {
    pub username: Option<String>,
    pub first_name: Option<String>,
    /// None keeps the current surname. Some(None) clears it.
    pub last_name: Option<Option<String>>,
}

pub struct UserService<'a>(pub &'a dyn UserRepo);

impl UserService<'_> {
    pub fn email(raw: &str) -> Result<String> {
        let email = raw.trim();
        let options = email_address::Options::default()
            .without_display_text()
            .with_required_tld()
            .without_domain_literal();
        email_address::EmailAddress::parse_with_options(email, options)
            .map_err(|_| Error::InvalidEmail)?;
        Ok(email.to_owned())
    }

    fn name(raw: String) -> Result<String> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(Error::InvalidProfile);
        }
        Ok(name.to_owned())
    }

    async fn ensure_username_available(&self, username: &str) -> Result<()> {
        if username.len() < 5
            || !username
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            return Err(Error::InvalidUsername);
        }
        if self.0.username_exists(username).await? {
            return Err(Error::UsernameTaken);
        }
        Ok(())
    }

    pub async fn create(&self, input: NewUser) -> Result<User> {
        self.ensure_username_available(&input.username).await?;
        let now = OffsetDateTime::now_utc();
        let user = User {
            id: Uuid::now_v7(),
            email: Self::email(&input.email)?,
            username: input.username,
            first_name: Self::name(input.first_name)?,
            last_name: input.last_name.map(Self::name).transpose()?,
            status: Status::Active,
            created_at: now,
            updated_at: now,
        };
        self.0.add(&user, &input.password_hash).await?;
        Ok(user)
    }

    pub async fn update(&self, id: Uuid, input: ProfileUpdate) -> Result<User> {
        if input.username.is_none() && input.first_name.is_none() && input.last_name.is_none() {
            return Err(Error::InvalidProfile);
        }
        let mut user = self.0.acquire(id).await?;
        if let Some(username) = input.username
            && user.username != username
        {
            self.ensure_username_available(&username).await?;
            user.username = username;
        }
        if let Some(name) = input.first_name {
            user.first_name = Self::name(name)?;
        }
        if let Some(name) = input.last_name {
            user.last_name = name.map(Self::name).transpose()?;
        }
        user.updated_at = OffsetDateTime::now_utc();
        self.0.save(&user).await?;
        Ok(user)
    }

    pub async fn set_status(&self, id: Uuid, status: Status) -> Result<()> {
        let mut user = self.0.acquire(id).await?;
        if user.status != status {
            user.status = status;
            user.updated_at = OffsetDateTime::now_utc();
            self.0.save(&user).await?;
        }
        Ok(())
    }
}
