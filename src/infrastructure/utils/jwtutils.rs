use std::time::{Duration, SystemTime};

use crate::infrastructure::{po::user_po::{UserPo,AuthUser}, utils::dyn_generator::{DYN_GENERATOR}};
use jsonwebtoken::{encode, Header, EncodingKey};
use log::debug;
//FIXME: 最好不要在这里去impl而是使用函数式的方式?
impl UserPo{
    pub fn generate_jwt(&self)->Result<String, jsonwebtoken::errors::Error>{
        let iat = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
        let exp = iat+ Duration::from_secs(*DYN_GENERATOR.lock().unwrap().exp_time() as u64).as_secs();
        let my_claims = AuthUser{
            id:self.id,
            username:self.username.clone(),
            iat: iat as usize,
            exp:exp as usize,
            iss:"bulb-blog".to_string(),
        };
        
        let token = DYN_GENERATOR.lock().unwrap().get_dyn_token();
        debug!("签名secret:{}",token);
        encode(&Header::default(), &my_claims, &EncodingKey::from_secret(token.as_ref()))
    }
}