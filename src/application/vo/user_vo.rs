use serde::{Serialize,Deserialize};
#[derive(Serialize,Deserialize)]
pub struct UserInfoVo{
    user_id:i64,
    username:String,
    avatar:Option<String>,
    email:Option<String>
}
#[derive(Serialize,Deserialize)]
pub struct LoginUserVo{
    username:String,
    password:String,
    vaild_password:Option<String>
}



