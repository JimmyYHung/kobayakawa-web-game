use config::{Config, Environment, File};
use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub cors: CorsConfig,
    pub rate_limit: RateLimitConfig,
    pub debug: DebugConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DebugConfig {
    pub enabled: bool,
    pub log_level: String,
    pub log_requests: bool,
    pub log_database_queries: bool,
    pub log_websocket_messages: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: Option<usize>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CorsConfig {
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<String>,
    pub allowed_headers: Vec<String>,
    pub allow_credentials: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RateLimitConfig {
    pub requests_per_second: u32,
    pub burst: u32,
}

impl DebugConfig {
    /// Get the RUST_LOG environment variable value based on debug config
    pub fn get_rust_log_filter(&self) -> String {
        if self.enabled {
            // When debug is enabled, use the configured log level
            match self.log_level.as_str() {
                "trace" => "trace,tower_http=trace".to_string(),
                "debug" => "debug,tower_http=debug".to_string(),
                "info" => "info,tower_http=debug".to_string(),
                "warn" => "warn,tower_http=warn".to_string(),
                "error" => "error,tower_http=error".to_string(),
                _ => "info,tower_http=debug".to_string(),
            }
        } else {
            // When debug is disabled, only show warnings and errors
            "warn".to_string()
        }
    }

    /// Apply this debug config to the tracing subscriber
    pub fn init_tracing(&self) {
        // Only set RUST_LOG if it's not already set
        if std::env::var("RUST_LOG").is_err() {
            std::env::set_var("RUST_LOG", self.get_rust_log_filter());
        }

        // Initialize tracing subscriber
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                    tracing_subscriber::EnvFilter::new(self.get_rust_log_filter())
                }),
            )
            .init();
    }
}

impl AppConfig {
    pub fn load() -> Result<Self, config::ConfigError> {
        let config = Config::builder()
            // Start with defaults
            .set_default("server.host", "0.0.0.0")?
            .set_default("server.port", 3000)?
            .set_default("database.url", "sqlite:kobayakawa.db?mode=rwc")?
            .set_default("database.max_connections", 10)?
            .set_default(
                "cors.allowed_origins",
                vec!["http://localhost:5173", "http://localhost:3000"],
            )?
            .set_default(
                "cors.allowed_methods",
                vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"],
            )?
            .set_default(
                "cors.allowed_headers",
                vec!["Content-Type", "Authorization", "X-Requested-With"],
            )?
            .set_default("cors.allow_credentials", true)?
            .set_default("rate_limit.requests_per_second", 100)?
            .set_default("rate_limit.burst", 200)?
            .set_default("debug.enabled", false)?
            .set_default("debug.log_level", "info")?
            .set_default("debug.log_requests", false)?
            .set_default("debug.log_database_queries", false)?
            .set_default("debug.log_websocket_messages", false)?
            // Then override with files
            .add_source(File::with_name("config").required(false))
            .add_source(File::with_name("debug.config").required(false))
            // Finally override with environment variables
            .add_source(Environment::with_prefix("APP").separator("__"))
            .build()?;

        config.try_deserialize()
    }

    pub fn server_addr(&self) -> SocketAddr {
        format!("{}:{}", self.server.host, self.server.port)
            .parse()
            .unwrap()
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 3000,
                workers: None,
            },
            database: DatabaseConfig {
                url: "sqlite:kobayakawa.db?mode=rwc".to_string(),
                max_connections: 10,
            },
            cors: CorsConfig {
                allowed_origins: vec![
                    "http://localhost:5173".to_string(),
                    "http://localhost:3000".to_string(),
                ],
                allowed_methods: vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                allowed_headers: vec![
                    "Content-Type".to_string(),
                    "Authorization".to_string(),
                    "X-Requested-With".to_string(),
                ],
                allow_credentials: true,
            },
            rate_limit: RateLimitConfig {
                requests_per_second: 100,
                burst: 200,
            },
            debug: DebugConfig {
                enabled: false,
                log_level: "info".to_string(),
                log_requests: false,
                log_database_queries: false,
                log_websocket_messages: false,
            },
        }
    }
}
