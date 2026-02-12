use deadpool_redis::{Config as RedisPoolConfig, Pool, Runtime};
use log::info;

use crate::infrastructure::config::RedisConfig;

#[derive(Debug)]
pub enum RedisError {
    ConnectionFailed(String),
}

impl std::fmt::Display for RedisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RedisError::ConnectionFailed(msg) => write!(f, "Redis connection failed: {}", msg),
        }
    }
}

impl std::error::Error for RedisError {}

/// 创建 Redis 连接池
/// 
/// # Arguments
/// * `config` - Redis 配置信息
/// 
/// # Returns
/// * `Ok(Pool)` - 成功创建的连接池
/// * `Err(RedisError)` - 连接失败
pub fn create_redis_pool(config: &RedisConfig) -> Result<Pool, RedisError> {
    let mut redis_cfg = RedisPoolConfig::default();
    
    let redis_url = match config.password() {
        None => format!("redis://{}:{}/{}", config.host(), config.port(), config.db()),
        Some(pwd) => format!("redis://:{}@{}:{}/{}", pwd, config.host(), config.port(), config.db()),
    };
    
    redis_cfg.url = Some(redis_url.clone());
    redis_cfg.connection = None;
    
    match redis_cfg.create_pool(Some(Runtime::Tokio1)) {
        Ok(pool) => {
            info!("Redis pool created successfully: redis://{}:{}/{}", 
                config.host(), config.port(), config.db());
            Ok(pool)
        }
        Err(e) => {
            let err_msg = format!("Failed to create Redis pool: {}", e);
            Err(RedisError::ConnectionFailed(err_msg))
        }
    }
}