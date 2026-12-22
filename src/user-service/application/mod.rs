pub mod access_control;
pub mod admin;
pub mod auth;
pub mod db;
pub mod user;

use crate::domain::errors::Result;

pub trait CommandHandler<C> {
    type Output;
    fn handle(&self, command: C) -> impl Future<Output = Result<Self::Output>> + Send;
}

pub trait QueryHandler<Q> {
    type Output;
    fn handle(&self, query: Q) -> impl Future<Output = Result<Self::Output>> + Send;
}
