use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub server_host: String,
    pub server_port: u16,
    pub jwt_secret: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://etrade_user:etrade_password@localhost:5432/etrade_db".to_string());
        let server_host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let server_port = env::var("SERVER_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .unwrap_or(8080);
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "super-secret-jwt-key-change-in-production-1234567890".to_string());

        Self {
            database_url,
            server_host,
            server_port,
            jwt_secret,
        }
    }
}
