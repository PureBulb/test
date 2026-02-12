use std::sync::Arc;

use crate::domian::repository::user_repo::UserRepo;
use sqlx::{Pool};
use deadpool_redis::{Pool as DeadPool};
use log::error;
use crate::infrastructure::po::user_po::UserPo;
struct UserRepoImpl{
    redis_pool:DeadPool,
    db_pool:Arc<Pool<sqlx::Postgres>>
}

impl UserRepo for UserRepoImpl{
    async fn get_user_by_id(&self,user_id:i64) ->Result<Option<UserPo>,String> {
           let target = "respository::user::get_user_by_username";
            let row = sqlx::query_as::<_,UserPo>("SELECT id,username,password FROM users WHERE id=$1")
            .bind(user_id)
            .fetch_optional(&*self.db_pool).await;
            match row {
                Ok(user) => Ok(user),
                Err(e) => {
                    error!(target:target,"failed to get user by id:{}:{}",user_id,e);
                    Err(format!("failed to get user by username:{}",e))
                }
            }
    }

    async  fn get_user_by_username(&self,username:String) ->Result<Option<UserPo>,String> {
            let target = "respository::user::get_user_by_username";
            let row = sqlx::query_as::<_,UserPo>("SELECT id,username,password FROM users WHERE username=$1")
            .bind(&username)
            .fetch_optional(&*self.db_pool).await;
            match row {
                Ok(user) => Ok(user),
                Err(e) => {
                    error!(target:target,"failed to get user by username:{}:{}",username,e);
                    Err(format!("failed to get user by username:{}",e))
                }
            }
    }

    async fn create_user(&self,user:UserPo)->Result<(),String> {
            let target = "respository::user::create_user";
            let res = sqlx::query("INSERT INTO users (id,username,password) VALUES ($1,$2,$3)")
            .bind(user.id)
            .bind(&user.username)
            .bind(user.password)
            .execute(&*self.db_pool).await;
            match res {
                Ok(_) => Ok(()),
                Err(e) => {
                    error!(target:target,"failed to create user:{}:{}",user.username,e);
                    Err(format!("failed to create user:{}",e))
                }
            }
    }
    
    async fn update_user_password(&self,username:String,new_password:String)->Result<(),String> {
         let target = "respository::user::update_user_password";
            let res = sqlx::query("UPDATE users SET password=$1 WHERE username=$2")
            .bind(new_password)
            .bind(&username)
            .execute(&*self.db_pool).await;
            match res {
                Ok(_) => Ok(()),
                Err(e) => {
                    error!(target:target,"failed to update password for user:{}:{}",username,e);
                    Err(format!("failed to update password for user:{}",e))
                }
            }
    }
}