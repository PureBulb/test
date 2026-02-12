use crate::infrastructure::po::user_po::UserPo;

pub trait UserRepo{
    async fn get_user_by_id(&self,user_id:i64)->Result<Option<UserPo>,String> ;
    async fn get_user_by_username(&self,username:String)->Result<Option<UserPo>,String>;
    async fn create_user(&self,user:UserPo)->Result<(),String>;
    async fn update_user_password(&self,username:String,password:String)->Result<(),String>;
}