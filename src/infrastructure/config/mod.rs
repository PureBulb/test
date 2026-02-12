use serde::{Deserialize, Serialize};
use serde_json;
pub mod server;
pub mod database;
pub mod security;
pub mod redis;
pub use server::Server;
pub use database::DatabaseConfig;
pub use security::SecurityConfig;
pub use redis::RedisConfig;
#[derive(Deserialize,Serialize,Debug,Clone)]
pub struct Config{
    pub server: Server,
    pub database:  DatabaseConfig,
    pub redis: RedisConfig,
    pub security: SecurityConfig,
}

impl Config{
    pub fn load_config()  ->Config{
        let file = std::fs::read_to_string("res/server.json").expect("Failed to read config file");
        let config: serde_json::Value = serde_json::from_str(&file).expect("Failed to parse config file");
        let config_data: Config = serde_json::from_value(config).expect("Failed to deserialize server config");
        config_data
    }
}