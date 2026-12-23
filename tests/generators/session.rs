use crate::dto::{Auth, UserData};
use crate::{checkers::assert_response, fixtures::Client, responses::session_response};
use froodi::async_impl::Container;
use sea_orm::{
    ConnectionTrait, DatabaseConnection,
    sea_query::{Expr, ExprTrait, Query},
};
use user_service::{infra::clock::UtcClock, interface::clock::Clock};
use uuid::Uuid;

pub async fn login(client: &Client, data: &UserData) -> Auth {
    let response = client
        .post("/api/v1/auth/email/login")
        .json(data.credentials())
        .await;
    assert_response(&response, 200, session_response());
    Auth::from_response(data.clone(), &response)
}

pub async fn expire_session(app: &Container, id: Uuid) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let clock = app.get::<UtcClock>().await.unwrap();
    let expire = Query::update()
        .table("sessions")
        .value("expires_at", clock.now())
        .and_where(Expr::col("id").eq(id))
        .to_owned();
    assert_eq!(db.execute(&expire).await.unwrap().rows_affected(), 1);
}
