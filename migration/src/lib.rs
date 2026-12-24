pub use sea_orm_migration::prelude::*;

mod m20261222_000001_users;
mod m20261222_000002_email_uniqueness;
mod m20261224_000001_outbox;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261222_000001_users::Migration),
            Box::new(m20261222_000002_email_uniqueness::Migration),
            Box::new(m20261224_000001_outbox::Migration),
        ]
    }
}
