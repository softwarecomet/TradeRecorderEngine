use dotenvy::dotenv;
use std::env;

pub struct AppConfig {
    pub database_url: String,
    pub base_url: String,
    pub api_key: String,
    /// gRPC server listen address (e.g. "0.0.0.0:50051")
    pub grpc_listen_addr: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenv().ok();
        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            base_url: env::var("BASE_URL").expect("BASE_URL must be set"),
            api_key: env::var("MASSIVE_API_KEY").expect("MASSIVE_API_KEY must be set"),
            grpc_listen_addr: env::var("GRPC_LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1:3001".to_string()),
        }
    }
}