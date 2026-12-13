//! Configuración del servidor AMLEX Courier (Florida -> LATAM).
//!
//! #PASO-01-ARRANQUE
//! Lee `DATABASE_URL`, `HOST`, `PORT`, `ADMIN_USER` y `ADMIN_PASSWORD` desde `.env` o variables de entorno.

use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub admin_user: String,
    pub admin_password: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://amlex_courier.db?mode=rwc".to_string());
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8090".to_string())
            .parse::<u16>()
            .map_err(|e| format!("PORT invalido: {e}"))?;
        let admin_user = env::var("ADMIN_USER").unwrap_or_else(|_| "admin".to_string());
        let admin_password = env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "amlex2026".to_string());

        Ok(Self {
            database_url,
            host,
            port,
            admin_user,
            admin_password,
        })
    }
}
