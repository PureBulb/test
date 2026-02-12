use sqlx::prelude::FromRow;
use serde::{Deserialize,Serialize};
#[derive(Deserialize,Serialize,FromRow)]
pub struct UserPo{
    pub id:i64,
    pub username:String,
    pub password:String,
    pub avatar:Option<String>
}

#[derive(Deserialize,Serialize,FromRow)]
pub struct PermissionPo{
    pub id:i64,
    pub permission_name:String,
    pub source:String
}

#[derive(Deserialize,Serialize,FromRow)]
pub struct RolePo{
    pub id:i64,
    pub role_name:String
}
#[derive(Deserialize,Serialize,FromRow)]
pub struct UserRole{
    pub user_id:i64,
    pub role_id:i64,
    pub username:String,
    pub role_name: String,
    pub password:String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthUser {
    #[serde(rename = "sub")]
    pub id: i64,
    pub username: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
}