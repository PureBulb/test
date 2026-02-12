
use std::sync::Arc;
use log::info;

use crate::infrastructure::config::Config;
use crate::infrastructure::db;
use crate::infrastructure::db::redis;
#[derive(Debug)]
pub enum AppStateError {
    DatabaseError(String),
    RedisError(redis::RedisError),
}

impl std::fmt::Display for AppStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppStateError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            AppStateError::RedisError(err) => write!(f, "Redis error: {}", err),
        }
    }
}

impl std::error::Error for AppStateError {}

impl From<redis::RedisError> for AppStateError {
    fn from(err: redis::RedisError) -> Self {
        AppStateError::RedisError(err)
    }
}

pub struct AppState{
    pub db_pool: Arc<sqlx::PgPool>,
    pub config: Arc<Config>,
    pub redis_pool: Arc<deadpool_redis::Pool>,
}

impl AppState{
    /// 初始化应用状态
    /// 
    /// # Returns
    /// * `Ok(AppState)` - 成功初始化
    /// * `Err(AppStateError)` - 初始化失败
    pub async fn new(config: &Config) -> Result<Self, AppStateError> {
        // 初始化数据库连接池
        let db_pool = db::postgres::init(config)
            .await
            .map_err(|e| AppStateError::DatabaseError(e.to_string()))?;
        
        info!("Database pool initialized successfully");
        
        // 初始化 Redis 连接池
        let redis_pool = redis::create_redis_pool(&config.redis)?;
        
        info!("AppState initialized successfully");
        
        Ok(AppState {
            db_pool: Arc::new(db_pool),
            config: Arc::new(config.clone()),
            redis_pool: Arc::new(redis_pool),
        })
    }
}

impl Clone for AppState {
    fn clone(&self) -> Self {
        AppState {
            db_pool: Arc::clone(&self.db_pool),
            config: Arc::clone(&self.config),
            redis_pool: Arc::clone(&self.redis_pool),
        }
    }
}