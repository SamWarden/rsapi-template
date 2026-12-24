use super::{Status, User};
use crate::domain::{
    errors::{Error, Result},
    event::{Event, EventType},
};
use crate::interface::{
    clock::Clock,
    password_hasher::PasswordHasher,
    repo::{event::EventRepo, user::UserRepo},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct NewUser {
    pub email: String,
    pub username: String,
    pub first_name: String,
    pub last_name: Option<String>,
    pub password: String,
}

pub struct ProfileUpdate {
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

pub struct UserService {
    pub clock: Arc<dyn Clock>,
    pub event_repo: Arc<dyn EventRepo>,
    pub user_repo: Arc<dyn UserRepo>,
    pub password_hasher: Arc<dyn PasswordHasher>,
}

impl UserService {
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

    pub async fn verify_password(&self, password: String, password_hash: String) -> Result<()> {
        self.password_hasher.verify(password, password_hash).await
    }

    pub async fn create(&self, input: NewUser) -> Result<User> {
        let password_hash = self.hash_new_password(input.password).await?;
        self.ensure_username_available(&input.username).await?;
        let now = self.clock.now();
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
        self.user_repo.add(&user, &password_hash).await?;
        self.event_repo
            .add(Event::new(EventType::UserCreated, now, user.id))
            .await?;
        Ok(user)
    }

    pub async fn update(&self, id: Uuid, input: ProfileUpdate) -> Result<User> {
        let mut user = self.user_repo.acquire(id).await?;
        if let Some(username) = input.username
            && user.username != username
        {
            self.ensure_username_available(&username).await?;
            user.username = username;
        }
        if let Some(name) = input.first_name {
            user.first_name = Self::name(name)?;
        }
        user.last_name = input.last_name.map(Self::name).transpose()?;
        user.updated_at = self.clock.now();
        self.user_repo.update(&user).await?;
        self.event_repo
            .add(Event::new(EventType::UserUpdated, user.updated_at, user.id))
            .await?;
        Ok(user)
    }

    pub async fn activate_user(&self, user_id: Uuid) -> Result<()> {
        self.set_user_status(user_id, Status::Active).await
    }

    pub async fn deactivate_user(&self, user_id: Uuid) -> Result<()> {
        self.set_user_status(user_id, Status::Inactive).await
    }

    // Lock the user until session creation or rotation completes.
    pub async fn require_active(&self, user_id: Uuid) -> Result<()> {
        if self.user_repo.acquire(user_id).await?.status != Status::Active {
            return Err(Error::Forbidden);
        }
        Ok(())
    }

    async fn hash_new_password(&self, password: String) -> Result<String> {
        if password.chars().count() < 10 {
            return Err(Error::WeakPassword);
        }
        self.password_hasher.hash(password).await
    }

    async fn set_user_status(&self, user_id: Uuid, status: Status) -> Result<()> {
        let mut user = self.user_repo.acquire(user_id).await?;
        if user.status != status {
            user.status = status;
            user.updated_at = self.clock.now();
            self.user_repo.update(&user).await?;
            let event_type = match status {
                Status::Active => EventType::UserActivated,
                Status::Inactive => EventType::UserDeactivated,
            };
            self.event_repo
                .add(Event::new(event_type, user.updated_at, user_id))
                .await?;
        }
        Ok(())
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
        if self.user_repo.username_exists(username).await? {
            return Err(Error::UsernameTaken {
                username: username.to_owned(),
            });
        }
        Ok(())
    }
}
