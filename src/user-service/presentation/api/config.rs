#[derive(Clone)]
pub struct HttpConfig {
    pub addr: std::net::SocketAddr,
    pub secure_cookies: bool,
}
