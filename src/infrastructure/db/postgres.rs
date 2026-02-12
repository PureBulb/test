use sqlx::{Pool};
use crate::infrastructure::config::Config;
use sqlx::postgres::PgPoolOptions;
pub async  fn init(config: &Config)->Result<Pool<sqlx::Postgres>, sqlx::Error>{
    let db_config = & config.database;
    let database_url = format!("postgres://{}:{}@{}/{}",
        db_config.user,
        db_config.password,
        db_config.url,
        db_config.database
    );
    let pool = PgPoolOptions::new()
    .max_connections(db_config.max_connections)
    .min_connections(db_config.min_connections)
    .connect(&database_url).await
    ;
    pool
}