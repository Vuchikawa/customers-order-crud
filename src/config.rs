use std::env;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub weather_api_base_url: String,
    pub log_filter: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        // Searches for a `.env` file in the current directory.
        dotenvy::dotenv().ok();

        // Uses a fallback value when `DATABASE_URL` is not set.
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://orders:orders@localhost:5432/orders".to_string());
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .context("PORT must be a number between 0 and 65535")?;
        let weather_api_base_url = env::var("WEATHER_API_BASE_URL")
            .unwrap_or_else(|_| "https://api.open-meteo.com".to_string());
        let log_filter = env::var("RUST_LOG").unwrap_or_else(|_| "info,sqlx=warn".to_string());

        Ok(Self {
            database_url,
            host,
            port,
            weather_api_base_url,
            log_filter,
        })
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
