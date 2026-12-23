use super::{login, user_data};
use crate::dto::Auth;
use crate::{checkers::assert_response, fixtures::Client, responses::created_admin_response};
use froodi::async_impl::Container;
use sea_orm::{
    ConnectionTrait, DatabaseConnection,
    sea_query::{Expr, ExprTrait, Query},
};
use uuid::Uuid;

pub async fn initialize_admin(client: &Client) -> Auth {
    let data = user_data();
    let response = client.post("/api/v1/admins/initialize").json(&data).await;
    assert_response(&response, 201, created_admin_response());
    let admin = login(client, &data).await;
    assert_eq!(response.body["user_id"], admin.id.to_string());
    admin
}

pub async fn grant_admin(app: &Container, id: Uuid) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let grant = Query::insert()
        .into_table("admins")
        .columns(["user_id"])
        .values_panic([id.into()])
        .to_owned();
    assert_eq!(db.execute(&grant).await.unwrap().rows_affected(), 1);
}

pub async fn revoke_admin(app: &Container, id: Uuid) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let revoke = Query::delete()
        .from_table("admins")
        .and_where(Expr::col("user_id").eq(id))
        .to_owned();
    assert_eq!(db.execute(&revoke).await.unwrap().rows_affected(), 1);
}
