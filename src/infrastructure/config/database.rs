#[derive(serde::Deserialize,serde::Serialize, Debug, Clone)]
pub struct DatabaseConfig{
    pub url: String,
    pub database: String,
    pub user: String,
    pub password: String,
    #[serde(default="default_max_connections")]
    pub max_connections: u32,
    #[serde(default="default_min_connections")]
    pub min_connections: u32,
}

fn default_max_connections() -> u32 {
    10
}

fn default_min_connections() -> u32 {
    5
}
