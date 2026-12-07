//! Environment configuration (.env is loaded in main.rs).

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_ttl_hours: i64,
    pub demo_mode: bool,
    pub cors_origin: String,
    pub run_migrations: bool,
}

fn var(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn flag(key: &str, default: bool) -> bool {
    match std::env::var(key) {
        Ok(v) => matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"),
        Err(_) => default,
    }
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL must be set (see .env.example)"),
            host: var("HOST", "127.0.0.1"),
            port: var("PORT", "8080").parse().expect("PORT must be a number"),
            jwt_secret: var("JWT_SECRET", "dev-secret-change-me"),
            jwt_ttl_hours: var("JWT_TTL_HOURS", "12").parse().unwrap_or(12),
            demo_mode: flag("DEMO_MODE", true),
            cors_origin: var("CORS_ORIGIN", "http://localhost:3000"),
            run_migrations: flag("RUN_MIGRATIONS", true),
        }
    }
}
