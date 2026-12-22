use envconfig::Envconfig;

#[derive(Clone, Envconfig)]
pub struct HttpConfig {
    #[envconfig(from = "SERVER_ADDR", default = "0.0.0.0:8080")]
    pub addr: std::net::SocketAddr,
    #[envconfig(from = "SECURE_COOKIES", default = "true")]
    pub secure_cookies: bool,
}
