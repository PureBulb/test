use serde::{Deserialize, Serialize};
#[derive(Debug,Deserialize,Serialize, Clone)]
pub struct RedisConfig {
    host: String,
    port: u16,
    password: Option<String>,
    db: u8,
}
impl RedisConfig {
    pub fn host(&self) -> String {
        self.host.clone()
    }
    pub fn port(&self) -> u16 {
        self.port
    }
    pub fn password(&self) -> Option<String> {
        self.password.clone()
    }
    pub fn db(&self) -> u8 {
        self.db
    }
}