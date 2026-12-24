mod checkers;
mod dto;
mod fixtures;
mod generators;
mod integration;
mod responses;

use fixtures::{Fixture, Suite};
use integration::{api, db, outbox};
use libtest_mimic::Arguments;

fn main() {
    let args = Arguments::from_args();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fixture = runtime.block_on(Fixture::new());
    let mut suite = Suite::new(fixture.clone());
    {
        let _entered = runtime.enter();
        suite.group("post_auth_email_signup", api::post_auth_email_signup::tests);
        suite.group("post_auth_email_login", api::post_auth_email_login::tests);
        suite.group("post_auth_refresh", api::post_auth_refresh::tests);
        suite.group("post_auth_logout", api::post_auth_logout::tests);
        suite.group("get_admins_initialized", api::get_admins_initialized::tests);
        suite.group("post_admins_initialize", api::post_admins_initialize::tests);
        suite.group("get_admins", api::get_admins::tests);
        suite.group("post_users", api::post_users::tests);
        suite.group("get_users", api::get_users::tests);
        suite.group("get_user", api::get_user::tests);
        suite.group("get_users_me", api::get_users_me::tests);
        suite.group("put_user", api::put_user::tests);
        suite.group("put_users_me", api::put_users_me::tests);
        suite.group("post_users_activate", api::post_users_activate::tests);
        suite.group("post_users_deactivate", api::post_users_deactivate::tests);
        suite.group("health", api::health::tests);
        suite.group("db", db::tests);
        suite.group("outbox", outbox::tests);
    }
    let result = libtest_mimic::run(&args, suite.cases);
    runtime.block_on(fixture.finish());
    result.exit();
}
