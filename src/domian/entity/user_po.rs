use serde::{Deserialize,Serialize};
use sqlx::FromRow;
#[derive(Deserialize,Serialize,FromRow)]
pub struct RolePermission{
    pub permission_id:i64,
    pub role_id:i64,
    pub permission_name:String,
    pub role_name: String,
    pub source:String
}
#[derive(Deserialize,Serialize,FromRow)]
pub struct UserRolePermission{
    pub user_id:i64,
    pub permission_id:i64,
    pub role_id:i64,
    pub username:String,
    pub permission_name:String,
    pub role_name: String,
    pub source:String
}