use std::env;

pub struct Config {
    pub database_url: String,
    pub port : u16,
    pub cookie_secure: bool,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL")
                .expect("DATABASE_URL MUST BE SET"),
            
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            
            cookie_secure: env::var("COOKIE_SECURE")
                .map(|v| v=="true").unwrap_or(false),
        }
    }
}