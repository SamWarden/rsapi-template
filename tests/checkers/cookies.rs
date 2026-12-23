use crate::fixtures::Response;
use axum_extra::extract::cookie::SameSite;

#[track_caller]
pub fn assert_session_cookies(response: &Response) {
    assert_cookies(response, 5400, 86400);
}

#[track_caller]
pub fn assert_cleared_cookies(response: &Response) {
    assert_cookies(response, 0, 0);
}

#[track_caller]
fn assert_cookies(response: &Response, access_ttl: i64, refresh_ttl: i64) {
    assert_eq!(response.cookies.len(), 2);
    for (name, path, ttl) in [
        ("access_token", "/", access_ttl),
        ("refresh_token", "/api/v1/auth/refresh", refresh_ttl),
    ] {
        let cookie = response.cookie(name);
        assert_eq!(cookie.value().is_empty(), ttl == 0, "{name}");
        assert_eq!(cookie.path(), Some(path), "{name}");
        assert_eq!(
            cookie.max_age().map(|age| age.whole_seconds()),
            Some(ttl),
            "{name}"
        );
        assert_eq!(cookie.http_only(), Some(true), "{name}");
        assert_eq!(cookie.secure(), Some(true), "{name}");
        assert_eq!(cookie.same_site(), Some(SameSite::Lax), "{name}");
    }
}
